"use client"

import * as React from "react"
import { Loader2, MessageCircle, Plus, Send, Sparkles } from "lucide-react"
import { toast } from "sonner"

import { EmptyState, ErrorState, PageHeader } from "@/components/molecules"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { Textarea } from "@/components/ui/textarea"
import { ApiError } from "@/lib/api-client"

import {
  acceptContributionProposal,
  acceptGoalProposal,
  createConversation,
  listConversations,
  listMessages,
  sendMessage,
} from "../api/client"
import {
  DISCLAIMER,
  proposalKey,
  type CompanionMessage,
  type ConversationSummary,
  type Proposal,
} from "../domain/types"
import { MarkdownMessage } from "./markdown-message"

const SUGGESTIONS = [
  "¿Cuánto necesito ahorrar al mes para un viaje en junio?",
  "¿Cómo ajusto mi meta si me suben el sueldo?",
  "¿Debería considerar la inflación para mi fondo de emergencia?",
]

function errorMessage(error: unknown) {
  if (error instanceof ApiError) {
    switch (error.code) {
      case "companion_unavailable":
        return "El asistente no está configurado en este servidor."
      case "companion_rate_limited":
        return "Enviaste muchos mensajes. Espera un momento."
      case "companion_provider_failed":
        return "El asistente no pudo responder. Intenta de nuevo."
      default:
        return error.detail ?? "No pudimos enviar tu mensaje."
    }
  }
  return "No pudimos enviar tu mensaje."
}

function ProposalCard({
  proposal,
  index,
  accepted,
  onAccept,
}: {
  proposal: Proposal
  index: number
  accepted: boolean
  onAccept: (proposal: Proposal) => Promise<void>
}) {
  const [busy, setBusy] = React.useState(false)

  const handleAccept = async () => {
    setBusy(true)
    try {
      await onAccept(proposal)
    } finally {
      setBusy(false)
    }
  }

  return (
    <Card className="mt-2 flex flex-col gap-2 border-primary/30 bg-primary/5 p-3">
      <div className="flex items-center gap-2">
        <Badge variant="outline">
          {proposal.kind === "goal" ? "Nueva meta" : "Abono"}
        </Badge>
        {accepted ? <Badge variant="secondary">Guardado</Badge> : null}
      </div>
      {proposal.kind === "goal" ? (
        <div className="text-sm">
          <p className="font-medium">{proposal.name}</p>
          <p className="text-muted-foreground">
            ${proposal.target_amount}
            {proposal.target_date ? ` · para ${proposal.target_date}` : ""}
          </p>
          {proposal.note ? (
            <p className="text-xs text-muted-foreground">{proposal.note}</p>
          ) : null}
        </div>
      ) : (
        <div className="text-sm">
          <p className="font-medium">${proposal.amount} para {proposal.goal_name}</p>
          <p className="text-muted-foreground">{proposal.date}</p>
        </div>
      )}
      <div>
        <Button
          type="button"
          size="sm"
          disabled={accepted || busy}
          onClick={handleAccept}
          aria-label={`Aceptar propuesta ${index + 1}`}
        >
          {accepted ? "Guardado" : busy ? "Guardando…" : "Aceptar"}
        </Button>
      </div>
    </Card>
  )
}

export function CompanionPage() {
  const [conversations, setConversations] = React.useState<ConversationSummary[]>(
    []
  )
  const [activeId, setActiveId] = React.useState<string | null>(null)
  const [messages, setMessages] = React.useState<CompanionMessage[]>([])
  const [loading, setLoading] = React.useState(true)
  const [error, setError] = React.useState<unknown>(null)
  const [input, setInput] = React.useState("")
  const [sending, setSending] = React.useState(false)
  const [accepted, setAccepted] = React.useState<Record<string, boolean>>({})
  const endRef = React.useRef<HTMLDivElement>(null)

  React.useEffect(() => {
    let cancelled = false
    listConversations()
      .then((result) => {
        if (cancelled) return
        setConversations(result.items)
        if (result.items[0]) setActiveId(result.items[0].id)
      })
      .catch((loadError: unknown) => {
        if (!cancelled) setError(loadError)
      })
      .finally(() => {
        if (!cancelled) setLoading(false)
      })
    return () => {
      cancelled = true
    }
  }, [])

  React.useEffect(() => {
    if (!activeId) return
    const controller = new AbortController()
    listMessages(activeId, controller.signal)
      .then((result) => {
        if (controller.signal.aborted) return
        setMessages(result.items)
      })
      .catch((loadError: unknown) => {
        if (loadError instanceof DOMException && loadError.name === "AbortError")
          return
        setError(loadError)
      })
    return () => controller.abort()
  }, [activeId])

  React.useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" })
  }, [messages, sending])

  const handleNew = async () => {
    try {
      const conversation = await createConversation()
      setConversations((current) => [
        { ...conversation, message_count: 0 },
        ...current,
      ])
      setActiveId(conversation.id)
      setMessages([])
    } catch (createError) {
      toast.error(errorMessage(createError))
    }
  }

  const handleSend = async (event: React.FormEvent) => {
    event.preventDefault()
    const content = input.trim()
    if (!content || sending) return

    setSending(true)
    setError(null)
    setInput("")

    const optimistic: CompanionMessage = {
      id: `local-${Date.now()}`,
      role: "user",
      content,
      proposals: [],
      created_at: new Date().toISOString(),
    }
    setMessages((current) => [...current, optimistic])

    try {
      let conversationId = activeId
      if (!conversationId) {
        const conversation = await createConversation()
        conversationId = conversation.id
        setConversations((current) => [
          { ...conversation, message_count: 0 },
          ...current,
        ])
        setActiveId(conversation.id)
      }

      const result = await sendMessage(conversationId, content)
      setMessages((current) => [...current, result.message])
      if (result.warnings.length > 0) {
        toast.info("Algunas propuestas no se pudieron leer.")
      }
    } catch (sendError) {
      setError(sendError)
      toast.error(errorMessage(sendError))
      setInput(content)
    } finally {
      setSending(false)
    }
  }

  const handleAccept = async (proposal: Proposal, messageId: string, index: number) => {
    const key = `${messageId}:${proposalKey(proposal, index)}`
    try {
      if (proposal.kind === "goal") {
        await acceptGoalProposal(proposal)
      } else {
        await acceptContributionProposal(proposal)
      }
      setAccepted((current) => ({ ...current, [key]: true }))
      toast.success(proposal.kind === "goal" ? "Meta creada" : "Abono registrado")
    } catch (acceptError) {
      toast.error(errorMessage(acceptError))
    }
  }

  return (
    <div className="flex flex-col gap-4 lg:gap-6">
      <PageHeader
        title="Asistente"
        description="Aclara dudas de planeación y convierte la conversación en metas."
        actions={
          <Button type="button" variant="outline" onClick={handleNew}>
            <Plus aria-hidden="true" />
            Nueva conversación
          </Button>
        }
      />

      {conversations.length > 0 ? (
        <div className="flex flex-wrap gap-2">
          {conversations.map((conversation) => (
            <Button
              key={conversation.id}
              type="button"
              size="sm"
              variant={conversation.id === activeId ? "default" : "outline"}
              onClick={() => {
                setMessages([])
                setActiveId(conversation.id)
              }}
            >
              <MessageCircle aria-hidden="true" />
              {conversation.title}
            </Button>
          ))}
        </div>
      ) : null}

      <Card className="flex min-h-[24rem] flex-col gap-3 p-4">
        {loading ? (
          <div className="flex flex-col gap-3">
            <Skeleton className="h-10 w-2/3" />
            <Skeleton className="ml-auto h-10 w-1/2" />
            <Skeleton className="h-10 w-3/5" />
          </div>
        ) : null}

        {!loading && messages.length === 0 ? (
          <EmptyState
            icon={<Sparkles aria-hidden="true" className="size-5" />}
            title="Pregúntame sobre tus planes"
            description="Puedo ayudarte a pensar plazos, montos y cómo repartir tu ahorro. No doy consejos de inversión."
            action={
              <div className="flex flex-wrap justify-center gap-2">
                {SUGGESTIONS.map((suggestion) => (
                  <Button
                    key={suggestion}
                    type="button"
                    size="sm"
                    variant="outline"
                    onClick={() => setInput(suggestion)}
                  >
                    {suggestion}
                  </Button>
                ))}
              </div>
            }
          />
        ) : null}

        <div className="flex flex-1 flex-col gap-3">
          {messages.map((message) => (
            <div
              key={message.id}
              className={
                message.role === "user"
                  ? "ml-auto max-w-[85%] rounded-xl bg-primary px-3 py-2 text-primary-foreground"
                  : "mr-auto max-w-[90%] rounded-xl bg-muted px-3 py-2"
              }
            >
              {message.role === "assistant" ? (
                <MarkdownMessage content={message.content} />
              ) : (
                <p className="whitespace-pre-wrap text-sm">{message.content}</p>
              )}
              {message.proposals.map((proposal, index) => (
                <ProposalCard
                  key={`${message.id}-${index}`}
                  proposal={proposal}
                  index={index}
                  accepted={Boolean(
                    accepted[`${message.id}:${proposalKey(proposal, index)}`]
                  )}
                  onAccept={(value) =>
                    handleAccept(value, message.id, index)
                  }
                />
              ))}
            </div>
          ))}
          {sending ? (
            <div className="mr-auto flex items-center gap-2 rounded-xl bg-muted px-3 py-2 text-sm text-muted-foreground">
              <Loader2 aria-hidden="true" className="size-4 animate-spin" />
              Pensando…
            </div>
          ) : null}
          <div ref={endRef} />
        </div>

        {error ? (
          <ErrorState
            title="No pudimos continuar"
            description={errorMessage(error)}
          />
        ) : null}

        <form onSubmit={handleSend} className="flex items-end gap-2">
          <Textarea
            value={input}
            onChange={(event) => setInput(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && !event.shiftKey) {
                event.preventDefault()
                event.currentTarget.form?.requestSubmit()
              }
            }}
            rows={1}
            placeholder="Escribe tu duda o plan… (Enter para enviar, Shift+Enter para salto de línea)"
            maxLength={2000}
            aria-label="Mensaje para el asistente"
            className="max-h-40 min-h-10 resize-none py-2"
          />
          <Button
            type="submit"
            disabled={sending || !input.trim()}
            className="shrink-0"
          >
            <Send aria-hidden="true" />
            Enviar
          </Button>
        </form>
        <p className="text-xs text-muted-foreground">{DISCLAIMER}</p>
      </Card>
    </div>
  )
}
