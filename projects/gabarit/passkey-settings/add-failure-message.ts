import {
  type PasskeySettingsLabels,
  classifyMfaFailure,
  classifyPasskeyError,
  isAuthPortError,
  isTooManyPasskeys,
} from '@masmarino/gabarit/auth'

export function addFailureMessage(err: unknown, text: PasskeySettingsLabels): string {
  return isAuthPortError(err) ? serverMessage(err, text) : browserMessage(err, text)
}

function serverMessage(err: { status: number }, text: PasskeySettingsLabels): string {
  if (isTooManyPasskeys(err)) {
    return text.tooManyPasskeys
  }
  if (err.status === 409) {
    return text.alreadyRegistered
  }
  switch (classifyMfaFailure(err)) {
    case 'unavailable':
      return text.passkeysUnavailable
    case 'rate-limited':
      return text.tooManyAttempts
    default:
      return text.addFailed
  }
}

function browserMessage(err: unknown, text: PasskeySettingsLabels): string {
  switch (classifyPasskeyError(err)) {
    case 'cancelled':
      return text.cancelled
    case 'already-registered':
      return text.alreadyRegistered
    case 'unsupported':
      return text.browserUnsupported
    default:
      return text.addFailed
  }
}
