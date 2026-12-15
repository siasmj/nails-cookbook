// Configure your import map in app/views/layouts/application.html.jinja
import "@hotwired/turbo"
import "./channels/index.js"

let searchTimeout

document.addEventListener("input", (event) => {
  const input = event.target
  const form = input.form
  if (input.name !== "q" || !form?.matches("[data-live-search]")) return

  clearTimeout(searchTimeout)
  if (event.isComposing) return

  searchTimeout = setTimeout(() => {
    if (form.isConnected) form.requestSubmit()
  }, 250)
})

document.addEventListener("submit", (event) => {
  if (event.target.matches("[data-live-search]")) clearTimeout(searchTimeout)
}, { capture: true })

document.addEventListener("click", (event) => {
  const button = event.target.closest("[data-delete-recipe]")
  if (!button) return

  const dialog = document.getElementById("delete-recipe-dialog")
  dialog.querySelector("form").action = button.dataset.deleteRecipe
  dialog.querySelector("[data-recipe-name]").textContent = button.dataset.recipeTitle
  dialog.showModal()
})

document.addEventListener("turbo:before-cache", () => {
  document.querySelector("#delete-recipe-dialog[open]")?.close()
})
