// Shared WebSocket consumer and `<turbo-cable-stream-source>` custom element.
import { createConsumer } from "@rails/actioncable"
import * as Turbo from "@hotwired/turbo"

const consumer = createConsumer()

if (!customElements.get("turbo-cable-stream-source")) {
  class TurboCableStreamSource extends HTMLElement {
    connectedCallback() {
      Turbo.connectStreamSource(this)
      const channel = this.getAttribute("channel") || "Turbo::StreamsChannel"
      const signed = this.getAttribute("signed-stream-name")
      if (!signed) return
      this.subscription = consumer.subscriptions.create(
        { channel, signed_stream_name: signed },
        {
          connected: () => this.setAttribute("connected", ""),
          disconnected: () => this.removeAttribute("connected"),
          received: (data) => this.dispatchEvent(new MessageEvent("message", { data })),
        }
      )
    }

    disconnectedCallback() {
      Turbo.disconnectStreamSource(this)
      if (this.subscription) {
        this.subscription.unsubscribe()
        this.subscription = null
      }
    }
  }
  customElements.define("turbo-cable-stream-source", TurboCableStreamSource)
}

export default consumer
