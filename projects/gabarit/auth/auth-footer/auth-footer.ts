import { ChangeDetectionStrategy, Component, Directive, input } from '@angular/core'
import { Button } from '@masmarino/gabarit/button'

@Directive({
  selector: '[gbtAuthFooterLink]',
  host: { class: 'gbt-auth-footer__link' },
})
export class AuthFooterLink {}

@Component({
  selector: 'gbt-auth-footer',
  imports: [Button],
  templateUrl: './auth-footer.html',
  styleUrl: './auth-footer.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AuthFooter {
  text = input.required<string>()
  href = input<string | null>(null)
  linkText = input('')
}
