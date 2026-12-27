import type { CommonFailureLabels } from './common'

export interface LoginLabels extends CommonFailureLabels {
  heading: string
  intro: string
  challengeHeading: string
  enrollmentHeading: string
  username: string
  password: string
  showPassword: string
  hidePassword: string
  submit: string
  submitting: string
  registerPrompt: string
  wrongCredentials: string
  loginFailed: string
  introBackupCode: string
  introPasskeyOrCode: string
  introPasskey: string
  introCode: string
  blockedByServer: string
  blockedByBrowser: string
  backToPasskeyOrApp: string
  backToPasskey: string
  backToApp: string
  useBackupCode: string
  back: string
  backupCodeLabel: string
  codeLabel: string
  verify: string
  verifying: string
  usePasskey: string
  passkeyValidating: string
  or: string
  passkeyPrompt: string
  enterBackupCode: string
  enterCode: string
  wrongCode: string
  verifyFailed: string
  cancelled: string
  browserUnsupported: string
  passkeyRefused: string
  passkeysUnavailable: string
  loginExpired: string
}

export const DEFAULT_LOGIN_LABELS: Readonly<LoginLabels> = Object.freeze<LoginLabels>({
  heading: 'Sign in',
  intro: 'Sign in to pick up where you left off.',
  challengeHeading: 'Two-step verification',
  enrollmentHeading: 'Two-factor authentication',
  username: 'Username',
  password: 'Password',
  showPassword: 'Show password',
  hidePassword: 'Hide password',
  submit: 'Sign in',
  submitting: 'Signing in',
  registerPrompt: 'No account yet?',
  wrongCredentials: 'Incorrect username or password',
  loginFailed: 'Sign-in failed, try again.',
  introBackupCode: 'Enter one of your backup codes. Each code works only once.',
  introPasskeyOrCode: 'Use your passkey, or enter the 6-digit code from your app.',
  introPasskey:
    'Confirm it is really you with your passkey: fingerprint, face, device PIN or security key.',
  introCode: 'Enter the 6-digit code shown by your authenticator app.',
  blockedByServer: 'Passkeys are not available on this server. Use a backup code.',
  blockedByBrowser: 'This browser does not support passkeys. Use a backup code.',
  backToPasskeyOrApp: 'Use my passkey or my app',
  backToPasskey: 'Use my passkey',
  backToApp: 'Use the code from my app',
  useBackupCode: 'Use a backup code',
  back: 'Back',
  backupCodeLabel: 'Backup code',
  codeLabel: '6-digit code',
  verify: 'Verify',
  verifying: 'Verifying',
  usePasskey: 'Use a passkey',
  passkeyValidating: 'Waiting for your device',
  or: 'or',
  passkeyPrompt: 'Confirm on your device to sign in.',
  enterBackupCode: 'Enter a backup code',
  enterCode: 'Enter the 6-digit code from your app',
  wrongCode: 'Incorrect code',
  verifyFailed: 'Verification failed, try again.',
  cancelled: 'Operation cancelled',
  browserUnsupported: 'This browser does not support passkeys.',
  passkeyRefused: 'Passkey refused',
  passkeysUnavailable: 'Passkeys are not available on this server.',
  loginExpired: 'Your sign-in has expired, sign in again.',
  tooManyAttempts: 'Too many attempts, try again in a few minutes',
})
