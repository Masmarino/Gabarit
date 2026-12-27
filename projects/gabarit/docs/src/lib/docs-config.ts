import { InjectionToken, type Provider } from '@angular/core'

export interface DocsConfig {
  root: string
  /** A quote opening on one of these words in bold (`> **Note** …`) becomes a callout of that tone. */
  callouts: Readonly<Record<string, 'note' | 'warning'>>
}

export const DEFAULT_DOCS_CONFIG: Readonly<DocsConfig> = Object.freeze<DocsConfig>({
  root: '/docs',
  callouts: { note: 'note', warning: 'warning' },
})

export const DOCS_CONFIG = new InjectionToken<DocsConfig>('DOCS_CONFIG', {
  factory: () => DEFAULT_DOCS_CONFIG,
})

/** For an app that shows page titles in its own header. */
export const DOCS_TITLE = new InjectionToken<(title: string) => void>('DOCS_TITLE')

export function provideDocs(config: Partial<DocsConfig> = {}): Provider {
  return { provide: DOCS_CONFIG, useValue: { ...DEFAULT_DOCS_CONFIG, ...config } }
}
