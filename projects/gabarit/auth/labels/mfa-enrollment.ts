import type { CommonFailureLabels, EnrolledFactor } from './common'

export interface MfaEnrollmentLabels extends CommonFailureLabels {
  step: (current: number, total: number) => string
  choiceHeading: string
  scanHeading: string
  passkeyHeading: string
  codesHeading: string
  mandatory: string
  choiceLead: string
  passkeyOption: string
  recommended: string
  passkeyOptionText: string
  usePasskey: string
  appOption: string
  appOptionText: string
  useApp: string
  preparing: string
  back: string
  todoInstall: string
  todoScan: string
  todoKeep: string
  begin: string
  scanLead: string
  codeLabel: string
  activate: string
  verifying: string
  passkeyLead: string
  passkeyNameLabel: string
  defaultPasskeyName: string
  createPasskey: string
  creating: string
  promptOpen: string
  codesLead: (factor: EnrolledFactor) => string
  continue: string
  enterCode: string
  wrongCode: string
  startFailed: string
  activationFailed: string
  passkeyFailed: string
  alreadyRegistered: string
  cancelled: string
  browserUnsupported: string
  passkeysUnavailable: string
  loginExpired: string
  alreadySetUp: string
  nameTooLong: (max: number) => string
  nameControlCharacters: string
}

export const DEFAULT_MFA_ENROLLMENT_LABELS: Readonly<MfaEnrollmentLabels> =
  Object.freeze<MfaEnrollmentLabels>({
    step: (current, total) => `Step ${current} of ${total}`,
    choiceHeading: 'Protect your account',
    scanHeading: 'Set up your app',
    passkeyHeading: 'Create your passkey',
    codesHeading: 'Save your backup codes',
    mandatory: 'Two-factor authentication is required to secure your account.',
    choiceLead: 'Choose how you will confirm your identity each time you sign in.',
    passkeyOption: 'Passkey',
    recommended: 'Recommended',
    passkeyOptionText:
      'Touch ID, Windows Hello, a PIN or a security key: nothing to type, and impossible to phish.',
    usePasskey: 'Use a passkey',
    appOption: 'Authenticator app',
    appOptionText:
      'Google Authenticator, Authy, 1Password…: a 6-digit code to type each time you sign in.',
    useApp: 'Use an app',
    preparing: 'Preparing',
    back: 'Back',
    todoInstall: 'Install an authenticator app (Google Authenticator, Authy, 1Password…).',
    todoScan: 'Scan the QR code shown at the next step and enter the 6-digit code.',
    todoKeep: 'Keep your backup codes: they will get you in if you lose your phone.',
    begin: 'Get started',
    scanLead:
      'Scan this QR code with your authenticator app, then enter the 6-digit code it shows.',
    codeLabel: '6-digit code',
    activate: 'Activate',
    verifying: 'Verifying',
    passkeyLead:
      'Give this key a name to recognise it later, then confirm with your device: Touch ID, Windows Hello, PIN or security key.',
    passkeyNameLabel: 'Key name (optional)',
    defaultPasskeyName: 'Passkey',
    createPasskey: 'Create the passkey',
    creating: 'Creating',
    promptOpen: 'Confirm on your device to create the key.',
    codesLead: (factor) =>
      `Two-factor authentication is on. These codes will not be shown again: they let you sign in if you lose access to ${factor === 'passkey' ? 'your passkey' : 'your app'}, and each one works only once.`,
    continue: 'Continue',
    enterCode: 'Enter the 6-digit code from your app',
    wrongCode: 'Incorrect code',
    startFailed: 'The setup could not start, try again.',
    activationFailed: 'Activation failed, try again.',
    passkeyFailed: 'The passkey could not be created, try again.',
    alreadyRegistered: 'This key is already registered',
    cancelled: 'Operation cancelled',
    browserUnsupported: 'This browser does not support passkeys.',
    passkeysUnavailable: 'Passkeys are not available on this server.',
    loginExpired: 'Your sign-in has expired, sign in again.',
    alreadySetUp: 'Two-factor authentication is already set up, sign in again.',
    tooManyAttempts: 'Too many attempts, try again in a few minutes',
    nameTooLong: (max) => `The name must not be longer than ${max} characters`,
    nameControlCharacters: 'The name cannot contain control characters',
  })
