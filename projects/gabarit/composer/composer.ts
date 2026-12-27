import { booleanAttribute, ChangeDetectionStrategy, Component, input, output } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-composer',
  template: `
    <ng-content select="[before]" />
    <div class="gbt-composer__field"><ng-content /></div>
    <ng-content select="[after]" />
  `,
  styleUrl: './composer.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Composer {}

@Component({
  selector: 'gbt-composer-context',
  imports: [Icon],
  template: `
    <span class="gbt-composer-context__bar"></span>
    <gbt-icon [name]="icon()" />
    <span class="gbt-composer-context__words">
      <span class="gbt-composer-context__title">{{ title() }}</span>
      <span class="gbt-composer-context__excerpt"><ng-content /></span>
    </span>
    <button type="button" [attr.aria-label]="cancelLabel()" (click)="cancelled.emit()">
      <gbt-icon name="x" />
    </button>
  `,
  styleUrl: './composer-context.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ComposerContext {
  title = input.required<string>()
  icon = input('reply')
  cancelLabel = input('Cancel')
  cancelled = output<void>()
}

@Component({
  selector: 'gbt-attachment',
  imports: [Icon],
  template: `
    @if (picture(); as url) {
      <img [src]="url" [attr.alt]="name()" />
    } @else {
      <gbt-icon [name]="icon()" />
      <span class="gbt-attachment__name">{{ name() }}</span>
      <span class="gbt-attachment__size">{{ size() }}</span>
    }
    <button type="button" [attr.aria-label]="removeLabel()" (click)="removed.emit()">
      <gbt-icon name="x" />
    </button>
  `,
  styleUrl: './attachment.scss',
  host: { '[class.gbt-attachment--picture]': '!!picture()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Attachment {
  name = input.required<string>()
  size = input('')
  icon = input('file')
  picture = input<string | null>(null)
  removeLabel = input('Remove')
  removed = output<void>()
}

@Component({
  selector: 'gbt-composer-hint',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" /><ng-content />`,
  styleUrl: './composer-hint.scss',
  host: {
    '[attr.role]': "error() ? 'alert' : 'status'",
    '[class.gbt-composer-hint--error]': 'error()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ComposerHint {
  icon = input('info')
  error = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-composer-closed',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <span><ng-content /></span>
  `,
  styleUrl: './composer-closed.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ComposerClosed {
  icon = input<string | null>(null)
}

@Component({
  selector: 'gbt-composer-gate',
  imports: [Icon],
  template: `
    <div class="gbt-composer-gate__head">
      <gbt-icon [name]="icon()" />
      <span class="gbt-composer-gate__words">
        <span class="gbt-composer-gate__title">{{ title() }}</span>
        <span class="gbt-composer-gate__detail">{{ detail() }}</span>
      </span>
    </div>
    @if (body()) {
      <div class="gbt-composer-gate__body" tabindex="0" role="region" [attr.aria-label]="title()">
        {{ body() }}
      </div>
    }
    <div class="gbt-composer-gate__actions"><ng-content /></div>
  `,
  styleUrl: './composer-gate.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ComposerGate {
  title = input.required<string>()
  detail = input('')
  icon = input('shield-check')
  body = input('')
}
