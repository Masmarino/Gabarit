import { ChangeDetectionStrategy, Component } from '@angular/core'

@Component({
  selector: 'a[gbtCardLink]',
  template: '<ng-content />',
  styleUrl: './card-link.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'gbt-card__link' },
})
export class CardLink {}
