import { ChangeDetectionStrategy, Component, input, numberAttribute, output } from '@angular/core'

@Component({
  selector: 'gbt-image-cropper',
  template: `
    <img
      [src]="picture()"
      alt=""
      draggable="false"
      [style.width.px]="shown().width"
      [style.height.px]="shown().height"
      [style.left.px]="shown().x"
      [style.top.px]="shown().y"
    />
  `,
  styleUrl: './image-cropper.scss',
  host: {
    role: 'application',
    tabindex: '0',
    '[attr.aria-label]': 'label()',
    '[style.width.px]': 'size()',
    '[style.height.px]': 'size()',
    '(pointerdown)': 'down($event)',
    '(pointermove)': 'drag($event)',
    '(pointerup)': 'release()',
    '(pointercancel)': 'release()',
    '(wheel)': 'wheel($event)',
    '(keydown)': 'key($event)',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ImageCropper {
  picture = input.required<string>()
  /** `x` and `y` are negative once the picture goes past the frame's corner. */
  shown = input.required<{ x: number; y: number; width: number; height: number }>()
  size = input(260, { transform: numberAttribute })
  label = input.required<string>()
  moved = output<{ x: number; y: number }>()
  /** The factor to multiply the zoom by. */
  zoomed = output<number>()

  private held: { x: number; y: number } | null = null

  protected down(event: PointerEvent) {
    this.held = { x: event.clientX, y: event.clientY }
    const frame = event.currentTarget as HTMLElement
    frame.setPointerCapture?.(event.pointerId)
  }

  protected drag(event: PointerEvent) {
    if (!this.held) return
    this.moved.emit({ x: event.clientX - this.held.x, y: event.clientY - this.held.y })
    this.held = { x: event.clientX, y: event.clientY }
  }

  protected release() {
    this.held = null
  }

  protected wheel(event: WheelEvent) {
    event.preventDefault()
    this.zoomed.emit(1 - event.deltaY * 0.004)
  }

  protected key(event: KeyboardEvent) {
    const by = event.shiftKey ? 20 : 4
    const step = {
      ArrowLeft: { x: -by, y: 0 },
      ArrowRight: { x: by, y: 0 },
      ArrowUp: { x: 0, y: -by },
      ArrowDown: { x: 0, y: by },
    }[event.key]
    if (step) this.moved.emit(step)
    else if (event.key === '+' || event.key === '=') this.zoomed.emit(1.1)
    else if (event.key === '-') this.zoomed.emit(1 / 1.1)
    else return
    event.preventDefault()
  }
}
