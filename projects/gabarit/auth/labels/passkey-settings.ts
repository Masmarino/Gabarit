import type { CommonFailureLabels } from './common'

export interface PasskeySettingsLabels extends CommonFailureLabels {
  heading: string
  description: string
  loading: string
  loadFailed: string
  retry: string
  browserBlocked: string
  serverBlocked: string
  emptyHeading: string
  emptyMessage: string
  listLabel: string
  added: (absolute: boolean) => string
  lastUsed: (absolute: boolean) => string
  neverUsed: string
  delete: string
  deleteKey: (name: string) => string
  passkeyAdded: (name: string) => string
  passkeyGone: (name: string) => string
  addPasskey: string
  finishAppFirst: string
  deleteDialogHeading: string
  deleteDialogMessage: (name: string, lastFactor: boolean) => string
  deleteConfirm: string
  cancel: string
  close: string
  deleting: string
  addLead: string
  promptOpen: string
  nameLabel: string
  defaultPasskeyName: string
  currentPassword: string
  showPassword: string
  hidePassword: string
  create: string
  creating: string
  deleteLead: (name: string) => string
  lastFactorWarning: string
  continue: string
  checking: string
  nameTooLong: (max: number) => string
  nameControlCharacters: string
  enterPassword: string
  wrongPassword: string
  tooManyPasskeys: string
  alreadyRegistered: string
  passkeysUnavailable: string
  addFailed: string
  cancelled: string
  browserUnsupported: string
  deleteFailed: string
  signedOut: string
}

const LAST_FACTOR =
  'This is your last factor: you will have to set up a new one the next time you sign in.'

export const DEFAULT_PASSKEY_SETTINGS_LABELS: Readonly<PasskeySettingsLabels> =
  Object.freeze<PasskeySettingsLabels>({
    heading: 'Passkeys',
    description:
      'Confirm your sign-in with your fingerprint, your face or the PIN of your device, or with a security key.',
    loading: 'Loading passkeys…',
    loadFailed: 'Passkeys could not be loaded.',
    retry: 'Retry',
    browserBlocked:
      'This browser does not support passkeys: you cannot add one here, but you can delete the ones you already have.',
    serverBlocked:
      'Passkeys are not available on this server. You cannot add one, but you can delete the ones you already have.',
    emptyHeading: 'No passkeys',
    emptyMessage: 'Add one to confirm your sign-in with a gesture, without a code to copy.',
    listLabel: 'Registered passkeys',
    added: (absolute) => (absolute ? 'Added on' : 'Added'),
    lastUsed: (absolute) => (absolute ? 'Last used on' : 'Last used'),
    neverUsed: 'Never used',
    delete: 'Delete',
    deleteKey: (name) => `Delete the key ${name}`,
    passkeyAdded: (name) => `Passkey “${name}” added.`,
    passkeyGone: (name) => `The passkey “${name}” no longer exists.`,
    addPasskey: 'Add a passkey',
    finishAppFirst: 'Finish setting up the authenticator app first.',
    deleteDialogHeading: 'Delete this passkey?',
    deleteDialogMessage: (name, lastFactor) =>
      `“${name}” will no longer let you sign in. You will be signed out of all your devices and will have to sign in again.` +
      (lastFactor ? ` ${LAST_FACTOR}` : ''),
    deleteConfirm: 'Delete',
    cancel: 'Cancel',
    close: 'Close',
    deleting: 'Deleting',
    addLead: 'Name this key and confirm your password: your device will then ask you to confirm.',
    promptOpen: 'Confirm on your device to create the key.',
    nameLabel: 'Key name (optional)',
    defaultPasskeyName: 'Passkey',
    currentPassword: 'Current password',
    showPassword: 'Show password',
    hidePassword: 'Hide password',
    create: 'Create the passkey',
    creating: 'Creating',
    deleteLead: (name) => `Confirm your password to delete “${name}”.`,
    lastFactorWarning: LAST_FACTOR,
    continue: 'Continue',
    checking: 'Checking',
    nameTooLong: (max) => `The name must not be longer than ${max} characters`,
    nameControlCharacters: 'The name cannot contain control characters',
    enterPassword: 'Enter your password',
    wrongPassword: 'Incorrect password',
    tooManyPasskeys:
      'You have reached the maximum number of passkeys: delete one before adding another.',
    alreadyRegistered: 'This key is already registered',
    passkeysUnavailable: 'Passkeys are not available on this server.',
    addFailed: 'The passkey could not be created, try again.',
    cancelled: 'Operation cancelled',
    browserUnsupported: 'This browser does not support passkeys.',
    deleteFailed: 'The passkey could not be deleted, try again.',
    tooManyAttempts: 'Too many attempts, try again in a few minutes',
    signedOut: 'You have been signed out. Sign in again to continue.',
  })
