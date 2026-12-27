import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  numberAttribute,
} from '@angular/core'

@Component({
  selector: 'gbt-mention-count',
  template: `
    @for (value of shown(); track value) {
      <span class="gbt-mention-count">{{ value }}</span>
    }
  `,
  styleUrl: './mention-count.scss',
  host: { 'aria-hidden': 'true', '[class.gbt-mention-count--accent]': 'accent()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MentionCount {
  count = input.required<number, unknown>({ transform: numberAttribute })
  accent = input(false, { transform: booleanAttribute })

  /** A list of one: a new number is a new element, which replays its animation. */
  protected readonly shown = computed(() => {
    const count = this.count()
    return count > 0 ? [count > 99 ? '99+' : `${count}`] : []
  })
}
