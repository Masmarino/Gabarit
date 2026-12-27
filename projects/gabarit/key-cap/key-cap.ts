import { ChangeDetectionStrategy, Component } from '@angular/core'

@Component({
  selector: 'gbt-key-cap',
  template: `<kbd><ng-content /></kbd>`,
  styleUrl: './key-cap.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KeyCap {}
