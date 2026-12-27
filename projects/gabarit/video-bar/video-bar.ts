import { ChangeDetectionStrategy, Component, input, numberAttribute, output } from '@angular/core'

@Component({
  selector: 'gbt-video-bar',
  template: `
    <ng-content />
    <span>{{ at() }}</span>
    <input
      type="range"
      min="0"
      max="1"
      step="0.001"
      [value]="share()"
      [attr.aria-label]="label()"
      [attr.aria-valuetext]="at()"
      [style.--share]="share()"
      (input)="moved($event)"
    />
    <span>{{ length() }}</span>
  `,
  styleUrl: './video-bar.scss',
  host: { role: 'group' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class VideoBar {
  label = input.required<string>()
  /** From 0 to 1. */
  share = input(0, { transform: numberAttribute })
  at = input('')
  length = input('')
  /** From 0 to 1. */
  seek = output<number>()

  protected moved(event: Event) {
    this.seek.emit(Number((event.target as HTMLInputElement).value))
  }
}
