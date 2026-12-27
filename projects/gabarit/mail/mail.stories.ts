import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { MailRow, FoldedMail, MailPaper, PicturePlace, AddressToken, HeaderLine } from './mail'

const meta: Meta<MailRow> = {
  title: 'Organisms/Mail',
  component: MailRow,
}

export default meta
type Story = StoryObj<MailRow>

const defaultTemplate = `<div style="display:grid;gap:10px;width:360px">
        <button gbtMailRow type="button" from="Ada King" subject="Lunch on Friday" excerpt="See you at noon in front of the station, I have booked a table for four." time="10:12" unread starred [count]="3"><gbt-avatar portrait name="Ada King" /></button>
        <button gbtMailRow type="button" from="Paul Noir" subject="Your tickets" excerpt="They are joined to this mail." time="Yesterday" folder="Travel" chosen><gbt-avatar portrait name="Paul Noir" /></button>
        <button gbtFoldedMail type="button" from="Ada" excerpt="Noon suits me too, thank you!" time="9:58"><gbt-avatar name="Ada King" size="sm" /></button>
        <div>
          <gbt-header-line title="To"><gbt-address-token name="Ada" address="ada@example.org"><button gbtMediaButton type="button" icon="x" [size]="18" [iconSize]="10" aria-label="Remove Ada"></button></gbt-address-token><gbt-address-token name="hugo" [valid]="false" /></gbt-header-line>
        </div>
        <gbt-mail-paper><p>Hello,</p><blockquote>See you at noon?</blockquote><gbt-picture-place [width]="220" [height]="70">Picture blocked</gbt-picture-place></gbt-mail-paper>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [
        MailRow,
        FoldedMail,
        MailPaper,
        PicturePlace,
        AddressToken,
        HeaderLine,
        Avatar,
        MediaButton,
      ],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
