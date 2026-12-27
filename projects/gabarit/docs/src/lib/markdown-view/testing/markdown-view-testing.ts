import { TestBed } from '@angular/core/testing'
import { MarkdownView } from '../markdown-view'

export function render(content: string, headingOffset?: number) {
  const fixture = TestBed.createComponent(MarkdownView)
  fixture.componentRef.setInput('content', content)
  if (headingOffset !== undefined) {
    fixture.componentRef.setInput('headingOffset', headingOffset)
  }
  fixture.detectChanges()
  return fixture.nativeElement as HTMLElement
}
