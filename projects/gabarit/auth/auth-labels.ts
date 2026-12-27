import { InjectionToken, type Provider, computed, inject, type Signal } from '@angular/core'
import type { TotpQrLabels } from './labels/totp-qr'
import type { BackupCodesLabels } from './labels/backup-codes'
import type { MfaEnrollmentLabels } from './labels/mfa-enrollment'
import type { LoginLabels } from './labels/login'
import type { RegisterLabels } from './labels/register'
import type { ActivateLabels } from './labels/activate'
import type { ResetPasswordLabels } from './labels/reset-password'
import type { MfaSettingsLabels } from './labels/mfa-settings'
import type { PasskeySettingsLabels } from './labels/passkey-settings'

export type { EnrolledFactor } from './labels/common'
export { DEFAULT_TOTP_QR_LABELS, type TotpQrLabels } from './labels/totp-qr'
export { DEFAULT_BACKUP_CODES_LABELS, type BackupCodesLabels } from './labels/backup-codes'
export { DEFAULT_MFA_ENROLLMENT_LABELS, type MfaEnrollmentLabels } from './labels/mfa-enrollment'
export { DEFAULT_LOGIN_LABELS, type LoginLabels } from './labels/login'
export { DEFAULT_REGISTER_LABELS, type RegisterLabels } from './labels/register'
export { DEFAULT_ACTIVATE_LABELS, type ActivateLabels } from './labels/activate'
export { DEFAULT_RESET_PASSWORD_LABELS, type ResetPasswordLabels } from './labels/reset-password'
export { DEFAULT_MFA_SETTINGS_LABELS, type MfaSettingsLabels } from './labels/mfa-settings'
export {
  DEFAULT_PASSKEY_SETTINGS_LABELS,
  type PasskeySettingsLabels,
} from './labels/passkey-settings'

export interface AuthLabels {
  totpQr?: Partial<TotpQrLabels>
  backupCodes?: Partial<BackupCodesLabels>
  mfaEnrollment?: Partial<MfaEnrollmentLabels>
  login?: Partial<LoginLabels>
  register?: Partial<RegisterLabels>
  activate?: Partial<ActivateLabels>
  resetPassword?: Partial<ResetPasswordLabels>
  mfaSettings?: Partial<MfaSettingsLabels>
  passkeySettings?: Partial<PasskeySettingsLabels>
}

export const AUTH_LABELS = new InjectionToken<AuthLabels>('AUTH_LABELS')

export function provideAuthLabels(labels: AuthLabels): Provider {
  return { provide: AUTH_LABELS, useValue: labels }
}

export function authLabels<K extends keyof AuthLabels, T extends object>(
  part: K,
  defaults: T,
  own: Signal<Partial<T>>,
): Signal<T> {
  const provided = inject(AUTH_LABELS, { optional: true })?.[part] as Partial<T> | undefined
  return computed(() => ({ ...defaults, ...defined(provided), ...defined(own()) }))
}

function defined<T extends object>(partial: Partial<T> | undefined): Partial<T> {
  if (!partial) {
    return {}
  }
  return Object.fromEntries(
    Object.entries(partial).filter(([, value]) => value !== undefined),
  ) as Partial<T>
}
