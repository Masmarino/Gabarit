import type { MfaSettingsLabels } from '@masmarino/gabarit/auth'

export type Prompt = 'enroll' | 'regenerate' | 'disable'

export interface PromptCopy {
  lead: string
  submit: string
  busy: string
  variant: 'primary' | 'secondary'
  failed: string
}

export interface RemovalCopy {
  title: string
  help: string
  action: string
  dialogHeading: string
  dialogMessage: string
  promptLead: string
  busy: string
}

/** Removing the app leaves the passkeys as a factor, or resets two-factor authentication. */
export function removalCopy(text: MfaSettingsLabels, hasPasskey: boolean): RemovalCopy {
  return hasPasskey
    ? {
        title: text.removeTitle,
        help: text.removeHelp,
        action: text.removeAction,
        dialogHeading: text.removeDialogHeading,
        dialogMessage: text.removeDialogMessage,
        promptLead: text.removePromptLead,
        busy: text.removeBusy,
      }
    : {
        title: text.resetTitle,
        help: text.resetHelp,
        action: text.resetAction,
        dialogHeading: text.resetDialogHeading,
        dialogMessage: text.resetDialogMessage,
        promptLead: text.resetPromptLead,
        busy: text.resetBusy,
      }
}

export function promptCopy(
  prompt: Prompt,
  text: MfaSettingsLabels,
  removal: RemovalCopy,
): PromptCopy {
  switch (prompt) {
    case 'enroll':
      return {
        lead: text.enrollLead,
        submit: text.enrollSubmit,
        busy: text.enrollBusy,
        variant: 'primary',
        failed: text.enrollFailed,
      }
    case 'regenerate':
      return {
        lead: text.regenerateLead,
        submit: text.regenerateSubmit,
        busy: text.regenerateBusy,
        variant: 'primary',
        failed: text.regenerateFailed,
      }
    case 'disable':
      return {
        lead: removal.promptLead,
        submit: text.disableSubmit,
        busy: text.disableCheckBusy,
        variant: 'secondary',
        failed: text.disableFailed,
      }
  }
}
