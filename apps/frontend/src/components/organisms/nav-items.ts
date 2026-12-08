import type { LucideIcon } from "lucide-react"
import {
  ArrowLeftRight,
  Camera,
  ChartColumn,
  Download,
  Layers,
  LayoutDashboard,
  Plug,
  Receipt,
  Repeat,
  Settings,
  Sparkles,
  Shield,
  Target,
  TrendingUp,
  Upload,
  Users,
  Wallet,
} from "lucide-react"

export type NavItem = {
  label: string
  href: string
  icon: LucideIcon
  adminOnly?: boolean
  disabled?: boolean
}

export type NavGroup = {
  label: string
  items: NavItem[]
}

export const NAV_GROUPS: NavGroup[] = [
  {
    label: "Principal",
    items: [
      { label: "Panel", href: "/", icon: LayoutDashboard },
      { label: "Movimientos", href: "/transactions", icon: Receipt },
      { label: "Inversiones", href: "/investments", icon: TrendingUp },
      { label: "Análisis", href: "/insights", icon: ChartColumn },
    ],
  },
  {
    label: "Planear",
    items: [
      { label: "Presupuestos", href: "/budgets", icon: Wallet, disabled: true },
      { label: "Metas", href: "/goals", icon: Target },
      { label: "Asistente", href: "/companion", icon: Sparkles },
      { label: "Recurrentes", href: "/recurring", icon: Repeat, disabled: true },
      {
        label: "Comparativa",
        href: "/comparison",
        icon: ArrowLeftRight,
        disabled: true,
      },
    ],
  },
  {
    label: "Datos",
    items: [
      { label: "Captura", href: "/capture", icon: Camera },
      { label: "Importar", href: "/imports", icon: Upload },
      { label: "Integraciones", href: "/integrations", icon: Plug },
      { label: "Conciliar", href: "/reconciliation", icon: Layers },
      { label: "Exportar", href: "/exports", icon: Download },
    ],
  },
]

export const ADMIN_GROUP: NavGroup = {
  label: "Administración",
  items: [
    { label: "Usuarios", href: "/admin/users", icon: Users, adminOnly: true },
    { label: "Catálogos", href: "/admin/catalogs", icon: Shield, adminOnly: true },
  ],
}

export const SETTINGS_ITEM: NavItem = {
  label: "Ajustes",
  href: "/settings",
  icon: Settings,
}

export const MOBILE_TABS: { label: string; href: string; icon: LucideIcon }[] = [
  { label: "Panel", href: "/", icon: LayoutDashboard },
  { label: "Movs", href: "/transactions", icon: Receipt },
  { label: "Inversión", href: "/investments", icon: TrendingUp },
  { label: "Análisis", href: "/insights", icon: ChartColumn },
]

export const MOBILE_MORE = { label: "Más", icon: Repeat }

export function isActivePath(pathname: string, href: string) {
  if (href === "/") return pathname === "/"
  return pathname === href || pathname.startsWith(`${href}/`)
}
