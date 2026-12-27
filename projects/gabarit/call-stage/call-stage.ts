import { booleanAttribute, ChangeDetectionStrategy, Component, input, output } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-call-bar',
  template: `<ng-content />`,
  styleUrl: './call-bar.scss',
  host: { role: 'toolbar', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CallBar {
  label = input.required<string>()
}

@Component({
  selector: 'button[gbtCallControl]',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" />`,
  styleUrl: './call-control.scss',
  host: { '[attr.data-look]': 'look()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CallControl {
  icon = input.required<string>()
  /** `on` and `off`: the state of what the control cuts. */
  look = input<'on' | 'off' | 'leave'>('off')
}

@Component({
  selector: 'gbt-call-status',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-call-status__label"><ng-content /></span>
    {{ trailing() }}
  `,
  styleUrl: './call-status.scss',
  host: { role: 'status', '[class.gbt-call-status--live]': 'live()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CallStatus {
  icon = input('lock')
  live = input(false, { transform: booleanAttribute })
  trailing = input('')
}

@Component({
  selector: 'gbt-call-lobby',
  imports: [Icon],
  template: `
    <span class="gbt-call-lobby__sign"><gbt-icon [name]="icon()" /></span>
    <h2>{{ title() }}</h2>
    <span class="gbt-call-lobby__faces"><ng-content select="[face]" /></span>
    <p>{{ who() }}</p>
    @if (note()) {
      <p class="gbt-call-lobby__note"><gbt-icon name="lock" /> {{ note() }}</p>
    }
    <ng-content />
  `,
  styleUrl: './call-lobby.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CallLobby {
  title = input.required<string>()
  icon = input('volume')
  who = input('')
  note = input('')
}

@Component({
  selector: 'gbt-share-panel',
  template: `
    <h2>{{ title() }}</h2>
    <p>{{ detail() }}</p>
    <ng-content />
  `,
  styleUrl: './share-panel.scss',
  host: { role: 'group', '[attr.aria-label]': 'title()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SharePanel {
  title = input.required<string>()
  detail = input('')
}

@Component({
  selector: 'button[gbtSourceTile]',
  imports: [Icon],
  template: `
    <span class="gbt-source-tile__picture">
      @if (picture(); as url) {
        <img [src]="url" alt="" />
      } @else {
        <gbt-icon [name]="icon()" />
      }
    </span>
    <span class="gbt-source-tile__name">{{ title() }}</span>
  `,
  styleUrl: './source-tile.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SourceTile {
  title = input.required<string>()
  icon = input('monitor')
  picture = input<string | null>(null)
}

@Component({
  selector: 'gbt-zoom-controls',
  imports: [Icon],
  template: `
    <button
      type="button"
      [attr.aria-label]="outLabel()"
      [disabled]="least()"
      (click)="step.emit('out')"
    >
      <gbt-icon name="zoom-out" />
    </button>
    @if (level()) {
      <button
        type="button"
        [attr.aria-label]="level() + ', ' + fitLabel()"
        (click)="step.emit('fit')"
      >
        {{ level() }}
      </button>
    }
    <button
      type="button"
      [attr.aria-label]="inLabel()"
      [disabled]="most()"
      (click)="step.emit('in')"
    >
      <gbt-icon name="zoom-in" />
    </button>
  `,
  styleUrl: './zoom-controls.scss',
  host: { role: 'group' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ZoomControls {
  level = input('')
  least = input(false, { transform: booleanAttribute })
  most = input(false, { transform: booleanAttribute })
  outLabel = input('Zoom out')
  fitLabel = input('back to the whole image')
  inLabel = input('Zoom in')
  step = output<'out' | 'fit' | 'in'>()
}
