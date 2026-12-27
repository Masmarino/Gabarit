export type GroundKind = 'light' | 'dark' | 'tinted'

/** Colours are `#RRGGBB`. */
export interface GroundAmbiance {
  readonly mode: 'light' | 'dark'
  readonly kind: GroundKind
  /** As CSS writes it: 0 runs upwards, 90 to the right. */
  readonly angle: number
  readonly stops: readonly string[]
  /** `x` and `y` go from 0 to 1 over the window, beyond for a light from outside. */
  readonly light: {
    readonly color: string
    readonly x: number
    readonly y: number
    readonly strength: number
  }
  readonly glass: string
  readonly ink: string
  readonly accent?: string
}
