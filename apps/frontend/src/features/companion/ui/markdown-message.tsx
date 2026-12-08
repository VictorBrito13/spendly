"use client"

import * as React from "react"
import ReactMarkdown, { type Components } from "react-markdown"
import remarkGfm from "remark-gfm"

// react-markdown passes a `node` prop that must not reach the DOM.
function clean<P extends { node?: unknown }>(props: P): Omit<P, "node"> {
  const rest = { ...props }
  delete (rest as { node?: unknown }).node
  return rest as Omit<P, "node">
}

const components: Components = {
  p: (props) => <p className="mb-2 last:mb-0" {...clean(props)} />,
  strong: (props) => (
    <strong className="font-semibold text-foreground" {...clean(props)} />
  ),
  em: (props) => <em className="italic" {...clean(props)} />,
  ul: (props) => (
    <ul className="mb-2 list-disc pl-5 last:mb-0" {...clean(props)} />
  ),
  ol: (props) => (
    <ol className="mb-2 list-decimal pl-5 last:mb-0" {...clean(props)} />
  ),
  li: (props) => <li className="mb-1" {...clean(props)} />,
  h1: (props) => (
    <h3 className="mb-2 text-base font-semibold" {...clean(props)} />
  ),
  h2: (props) => (
    <h3 className="mb-2 text-base font-semibold" {...clean(props)} />
  ),
  h3: (props) => (
    <h4 className="mb-1 mt-2 text-sm font-semibold" {...clean(props)} />
  ),
  a: (props) => (
    <a
      className="font-medium underline underline-offset-2"
      target="_blank"
      rel="noopener noreferrer"
      {...clean(props)}
    />
  ),
  code: (props) => (
    <code
      className="rounded bg-foreground/10 px-1 py-0.5 font-mono text-[0.85em]"
      {...clean(props)}
    />
  ),
  pre: (props) => (
    <pre
      className="mb-2 overflow-x-auto rounded-lg bg-foreground/10 p-3 text-xs last:mb-0 [&>code]:bg-transparent [&>code]:p-0"
      {...clean(props)}
    />
  ),
  blockquote: (props) => (
    <blockquote
      className="mb-2 border-l-2 border-foreground/20 pl-3 text-muted-foreground last:mb-0"
      {...clean(props)}
    />
  ),
  table: (props) => (
    <div className="mb-2 w-full overflow-x-auto last:mb-0">
      <table className="w-full border-collapse text-left text-sm" {...clean(props)} />
    </div>
  ),
  thead: (props) => (
    <thead className="border-b border-foreground/20" {...clean(props)} />
  ),
  tr: (props) => (
    <tr className="border-b border-foreground/10 last:border-0" {...clean(props)} />
  ),
  th: (props) => (
    <th className="px-2 py-1.5 font-semibold" {...clean(props)} />
  ),
  td: (props) => (
    <td className="px-2 py-1.5 align-top" {...clean(props)} />
  ),
  hr: (props) => (
    <hr className="my-3 border-foreground/15" {...clean(props)} />
  ),
}

export function MarkdownMessage({ content }: { content: string }) {
  return (
    <div data-slot="markdown-message" className="text-sm break-words">
      <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
        {content}
      </ReactMarkdown>
    </div>
  )
}
