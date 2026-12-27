import { ChangeDetectionStrategy, Component } from '@angular/core'

const W = 1600
const H = 560
const LANES = 7
const laneY = (lane: number) => 50 + lane * ((H - 100) / (LANES - 1))

const COLORS = ['brand', 'indigo', 'patina', 'brand-2', 'indigo', 'patina', 'brand'] as const
type Color = (typeof COLORS)[number]

interface Line {
  d: string
  color: Color
}

interface Commit {
  x: number
  y: number
  color: Color
  hollow: boolean
  delay: number
}

interface Pulse {
  d: string
  color: Color
  duration: number
  delay: number
}

/** Seeded, so that the server and the browser draw the same graph. */
function random(seed: number): () => number {
  let state = seed
  return () => {
    state = (state + 0x6d2b79f5) | 0
    let t = Math.imul(state ^ (state >>> 15), 1 | state)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

function draw(): { lines: Line[]; commits: Commit[]; pulses: Pulse[] } {
  const next = random(20261004)
  const lines: Line[] = []
  const commits: Commit[] = []
  const pulses: Pulse[] = []

  for (let lane = 0; lane < LANES; lane++) {
    const y = laneY(lane)
    const color = COLORS[lane]
    lines.push({ d: `M0 ${y}H${W}`, color })
    for (let x = 40 + next() * 120; x < W - 30; x += 110 + next() * 170) {
      commits.push({ x, y, color, hollow: next() < 0.3, delay: next() * 6 })
    }
    if (lane % 2 === 0) {
      pulses.push({
        d: `M0 ${y}H${W}`,
        color,
        duration: 7 + next() * 6,
        delay: -next() * 10,
      })
    }
  }

  for (let n = 0; n < 9; n++) {
    const lane = Math.floor(next() * LANES)
    const to = lane === 0 ? 1 : lane === LANES - 1 ? LANES - 2 : lane + (next() < 0.5 ? -1 : 1)
    const x0 = 80 + next() * (W - 520)
    const length = 140 + next() * 220
    const [y0, y1] = [laneY(lane), laneY(to)]
    const color = COLORS[to]
    lines.push({
      d: `M${x0} ${y0}C${x0 + 50} ${y0} ${x0 + 40} ${y1} ${x0 + 90} ${y1}H${x0 + 90 + length}C${x0 + 140 + length} ${y1} ${x0 + 130 + length} ${y0} ${x0 + 180 + length} ${y0}`,
      color,
    })
    commits.push({
      x: x0 + 90 + length / 2,
      y: y1,
      color,
      hollow: false,
      delay: next() * 6,
    })
  }
  return { lines, commits, pulses }
}

const DRAWING = draw()

@Component({
  selector: 'gbt-git-field',
  templateUrl: './git-field.html',
  styleUrl: './git-field.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: {
    class: 'gbt-git-field',
    'aria-hidden': 'true',
  },
})
export class GitField {
  protected readonly width = W
  protected readonly height = H
  protected readonly tiles = [0, W]
  protected readonly drawing = DRAWING
}
