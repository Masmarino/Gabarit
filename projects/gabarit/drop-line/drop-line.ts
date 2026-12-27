import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-drop-line',
  template: ``,
  styleUrl: './drop-line.scss',
  host: { 'aria-hidden': 'true', '[class.gbt-drop-line--below]': "at() === 'below'" },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DropLine {
  at = input<'above' | 'below'>('above')
}
