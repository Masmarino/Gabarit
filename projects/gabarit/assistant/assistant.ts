import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-assistant-header',
  template: `
    <span class="gbt-assistant-header__portrait"><ng-content select="[portrait]" /></span>
    <span class="gbt-assistant-header__words">
      <h2>{{ name() }}</h2>
      <span class="gbt-assistant-header__status" role="status">{{ status() }}</span>
    </span>
    <ng-content />
  `,
  styleUrl: './assistant-header.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AssistantHeader {
  name = input.required<string>()
  status = input('')
}

@Component({
  selector: 'gbt-assistant-composer',
  template: `<ng-content /><ng-content select="[after]" />`,
  styleUrl: './assistant-composer.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AssistantComposer {}

@Component({
  selector: 'gbt-assistant-offer',
  template: `
    <h3>{{ title() }}</h3>
    <p>{{ detail() }}</p>
    <div class="gbt-assistant-offer__ideas"><ng-content /></div>
  `,
  styleUrl: './assistant-offer.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AssistantOffer {
  title = input.required<string>()
  detail = input('')
}

@Component({
  selector: 'gbt-assistant-welcome',
  template: `
    <div class="gbt-assistant-welcome__card">
      <ng-content select="[logo]" />
      <h2>{{ title() }}</h2>
      <p>{{ message() }}</p>
    </div>
    <ng-content />
    @if (note()) {
      <p class="gbt-assistant-welcome__note">{{ note() }}</p>
    }
  `,
  styleUrl: './assistant-welcome.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AssistantWelcome {
  title = input.required<string>()
  message = input('')
  note = input('')
}

@Component({
  selector: 'gbt-install-card',
  template: `
    <div class="gbt-install-card__head">
      <ng-content select="[mark]" />
      <h3>{{ title() }}</h3>
    </div>
    <p>{{ message() }}</p>
    <ng-content select="[progress]" />
    @if (note()) {
      <p class="gbt-install-card__note">{{ note() }}</p>
    }
    <div class="gbt-install-card__actions"><ng-content /></div>
  `,
  styleUrl: './install-card.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InstallCard {
  title = input.required<string>()
  message = input('')
  note = input('')
}
