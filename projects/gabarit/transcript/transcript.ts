import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-transcript-entry',
  template: `
    <div class="gbt-transcript-entry__card">
      <span class="gbt-transcript-entry__who">{{ who() }}</span>
      <ng-content />
    </div>
  `,
  styleUrl: './transcript.scss',
  host: { '[class.gbt-transcript-entry--mine]': 'mine()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TranscriptEntry {
  who = input.required<string>()
  mine = input(false, { transform: booleanAttribute })
}
