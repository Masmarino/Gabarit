import { ChangeDetectionStrategy, Component, computed, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-speaking-ring',
  template: `<i class="gbt-pulse__still"></i><i class="gbt-pulse__wave"></i>`,
  styleUrl: './pulse.scss',
  host: { 'aria-hidden': 'true', '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SpeakingRing {
  color = input('var(--color-success-vivid-base)')
}

@Component({
  selector: 'gbt-pulse-rings',
  template: `
    @for (rank of ranks(); track rank) {
      <i class="gbt-pulse__ringing" [style.animation-delay.ms]="(1600 / count()) * rank"></i>
    }
  `,
  styleUrl: './pulse.scss',
  host: { 'aria-hidden': 'true', '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PulseRings {
  color = input('var(--accent)')
  count = input(2, { transform: numberAttribute })

  protected readonly ranks = computed(() => Array.from({ length: this.count() }, (_, rank) => rank))
}
