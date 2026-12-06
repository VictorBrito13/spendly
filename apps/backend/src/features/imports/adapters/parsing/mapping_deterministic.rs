use rust_decimal::Decimal;

use crate::features::imports::application::ports::HeaderMapper;
use crate::features::imports::domain::{
    CanonicalField, DatasetKind, HeaderMapping, ImportError, MappingProposal, MappingSource,
    MappingWarning, SourceColumn, normalize_name,
};

/// Deterministic alias matcher; always runs before the optional AI mapper.
pub struct DeterministicHeaderMapper;

#[async_trait::async_trait]
impl HeaderMapper for DeterministicHeaderMapper {
    async fn propose(
        &self,
        dataset: DatasetKind,
        header_row: u32,
        headers: &[String],
    ) -> Result<MappingProposal, ImportError> {
        Ok(propose_mapping(dataset, header_row, headers))
    }
}

pub fn propose_mapping(
    dataset: DatasetKind,
    header_row: u32,
    headers: &[String],
) -> MappingProposal {
    let normalized: Vec<String> = headers
        .iter()
        .map(|header| normalize_header(header))
        .collect();
    let mut warnings = Vec::new();
    let mut fields = std::collections::BTreeMap::new();
    let mut used: std::collections::HashSet<usize> = std::collections::HashSet::new();

    let mut exact_candidates: Vec<(CanonicalField, Vec<usize>)> = Vec::new();
    for field in dataset.canonical_fields() {
        let candidates: Vec<usize> = normalized
            .iter()
            .enumerate()
            .filter(|(_, header)| aliases(*field).iter().any(|alias| header == alias))
            .map(|(index, _)| index)
            .collect();
        exact_candidates.push((*field, candidates));
    }

    for (field, candidates) in &exact_candidates {
        match candidates.as_slice() {
            [index] => {
                if used.insert(*index) {
                    fields.insert(*field, source_column(headers, *index, Decimal::ONE));
                }
            }
            [] => {}
            _ => warnings.push(MappingWarning::new(
                "ambiguous_header",
                format!(
                    "more than one column matches {}: {}",
                    field.as_str(),
                    candidates
                        .iter()
                        .map(|index| headers[*index].clone())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )),
        }
    }

    // Prefix fallback for workbook headers such as `Dia (mm/dd/yyyy)` or
    // `Categoría del gasto`. Summary columns are deliberately never matched.
    for field in dataset.canonical_fields() {
        if fields.contains_key(field) {
            continue;
        }
        let candidates: Vec<usize> = normalized
            .iter()
            .enumerate()
            .filter(|(index, header)| {
                !used.contains(index)
                    && !is_summary_header(header)
                    && aliases(*field)
                        .iter()
                        .any(|alias| alias.len() >= 3 && header.starts_with(alias))
            })
            .map(|(index, _)| index)
            .collect();
        if candidates.len() == 1 && used.insert(candidates[0]) {
            fields.insert(
                *field,
                source_column(headers, candidates[0], Decimal::new(80, 2)),
            );
        }
    }

    let mut mapping = HeaderMapping { fields, warnings };
    if !mapping.is_complete(dataset)
        && !mapping
            .warnings
            .iter()
            .any(|warning| warning.code == "ambiguous_header")
    {
        let missing = mapping
            .missing_required(dataset)
            .iter()
            .map(|field| field.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        mapping.warnings.push(MappingWarning::new(
            "missing_required_field",
            format!("required header fields not found: {missing}"),
        ));
    }

    MappingProposal {
        header_row,
        mapping,
        source: MappingSource::Deterministic,
        warnings: Vec::new(),
    }
}

fn source_column(headers: &[String], index: usize, confidence: Decimal) -> SourceColumn {
    SourceColumn {
        header: headers.get(index).cloned().unwrap_or_default(),
        index: u16::try_from(index).unwrap_or(u16::MAX),
        confidence: Some(confidence),
    }
}

fn is_summary_header(normalized: &str) -> bool {
    normalized.contains("total")
        || normalized.starts_with("semana")
        || normalized.starts_with("balance")
        || normalized.starts_with("ahorro")
}

pub fn normalize_header(value: &str) -> String {
    normalize_name(value)
}

pub fn score_headers(dataset: DatasetKind, headers: &[String]) -> usize {
    let proposal = propose_mapping(dataset, 0, headers);
    proposal.mapping.fields.len()
}

fn aliases(field: CanonicalField) -> &'static [&'static str] {
    match field {
        CanonicalField::Date => &[
            "date",
            "fecha",
            "dia",
            "diammddyyyy",
            "fechadeoperacion",
            "fechaoperacion",
        ],
        CanonicalField::IncomeAmount => &["income", "ingreso"],
        CanonicalField::ExpenseAmount => &["expense", "gasto"],
        CanonicalField::Note => &[
            "note",
            "nota",
            "notas",
            "descripcion",
            "concepto",
            "detalle",
        ],
        CanonicalField::Category => &[
            "category",
            "categoria",
            "categoriadelgasto",
            "categoriagasto",
        ],
        CanonicalField::Custodian => &["custodian", "custodio", "custodiocuenta", "cuenta"],
        CanonicalField::TransferFrom => &[
            "transferfrom",
            "fromcustodian",
            "from",
            "custodioorigen",
            "origen",
            "desde",
        ],
        CanonicalField::TransferTo => &[
            "transferto",
            "tocustodian",
            "to",
            "custodiodestino",
            "destino",
            "hacia",
        ],
        CanonicalField::TransactionType => &[
            "transactiontype",
            "type",
            "tipo",
            "tipotransaccion",
            "tipodeoperacion",
        ],
        CanonicalField::Asset => &[
            "asset",
            "assetsymbol",
            "activo",
            "simbolo",
            "simboloactivo",
            "monedaactivo",
        ],
        CanonicalField::OpType => &[
            "optype",
            "operationtype",
            "type",
            "tipo",
            "operacion",
            "tipooperacion",
        ],
        CanonicalField::FiatAmount => &[
            "fiatamount",
            "montofiat",
            "montofiatmxn",
            "importe",
            "montoimporte",
        ],
        CanonicalField::Quantity => &["quantity", "cantidad", "montocantidad", "unidades", "monto"],
        CanonicalField::PriceUsd => &[
            "priceusd",
            "precio",
            "preciousd",
            "precioactivo",
            "precioactivousd",
        ],
        CanonicalField::FeeUsd => &["feeusd", "comision", "comisionusd", "fee"],
    }
}
