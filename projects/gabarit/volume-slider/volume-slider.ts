import { ChangeDetectionStrategy, Component, input, model } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-volume-slider',
  imports: [Icon],
  template: `
    <gbt-icon [name]="level() <= 0 ? 'volume-off' : 'volume'" />
    <input
      type="range"
      min="0"
      max="1"
      step="0.05"
      [value]="level()"
      [style.--level.%]="level() * 100"
      [attr.aria-label]="label()"
      [attr.aria-valuetext]="percent(level())"
      (input)="changed($event)"
    />
  `,
  styleUrl: './volume-slider.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class VolumeSlider {
  label = input.required<string>()
  /** From 0 to 1. */
  level = model(1)

  protected percent(level: number): string {
    return `${Math.round(level * 100)} %`
  }

  protected changed(event: Event): void {
    this.level.set((event.target as HTMLInputElement).valueAsNumber)
  }
}
