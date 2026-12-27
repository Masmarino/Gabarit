import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-card-row',
  template: `
    <ng-content select="[leading]" />
    <div class="gbt-card-row__words">
      <span class="gbt-card-row__title">{{ title() }}</span>
      <span class="gbt-card-row__details"><ng-content select="[details]" /></span>
      @if (note()) {
        <span class="gbt-card-row__note">{{ note() }}</span>
      }
    </div>
    <span class="gbt-card-row__actions"><ng-content select="[actions]" /></span>
    <ng-content />
  `,
  styleUrl: './card-row.scss',
  host: { '[class.gbt-card-row--strong]': 'strong()', '[class.gbt-card-row--done]': 'done()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CardRow {
  title = input.required<string>()
  note = input('')
  strong = input(false, { transform: booleanAttribute })
  done = input(false, { transform: booleanAttribute })
}
