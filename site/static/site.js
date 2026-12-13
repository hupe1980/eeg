const de = document.documentElement.lang === "de";
const nav = document.querySelector(".toc details");
if (nav && matchMedia("(max-width: 59.99rem)").matches) nav.open = false;

for (const code of document.querySelectorAll("pre code")) {
  const button = document.createElement("button");
  const label = de ? "Kopieren" : "Copy";
  button.className = "copy";
  button.textContent = label;
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(code.innerText);
      button.textContent = de ? "Kopiert" : "Copied";
    } catch {
      const range = document.createRange();
      range.selectNodeContents(code);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      button.textContent = "Ctrl/⌘ + C";
    }
    setTimeout(() => button.textContent = label, 1800);
  });
  code.after(button);
}

const hour = document.querySelector("#hour");
if (hour) {
  const prices = document.querySelectorAll("[data-price]");
  const rows = document.querySelectorAll(".slots");
  const format = new Intl.NumberFormat(de ? "de" : "en", {minimumFractionDigits: 2});
  function display() {
    const index = hour.valueAsNumber;
    const time = [Math.floor(index / 4), index % 4 * 15].map(n => String(n).padStart(2, "0")).join(":");
    const price = format.format(prices[index].dataset.price);
    const reduced = [];
    for (const row of rows) {
      row.querySelector(".selected")?.classList.remove("selected");
      const cell = row.children[index];
      cell.classList.add("selected");
      if (cell.classList.contains("z")) reduced.push(row.parentElement.querySelector("strong").textContent);
    }
    const result = time + " · " + price + " €/MWh";
    document.querySelector(".readout output").value = result;
    hour.setAttribute("aria-valuetext", result + (de ? ", auf null reduziert für " : ", reduced to zero for ") + (reduced.join(", ") || (de ? "keine Anlage" : "none")));
  }
  hour.hidden = false;
  hour.addEventListener("input", display);
  display();
}

const filter = document.querySelector("#filter");
if (filter) {
  filter.parentElement.hidden = false;
  const cards = document.querySelectorAll(".card-link");
  filter.addEventListener("input", () => {
    let count = 0;
    for (const card of cards) {
      card.hidden = !card.textContent.toLowerCase().includes(filter.value.trim().toLowerCase());
      if (!card.hidden) count++;
    }
    filter.nextElementSibling.textContent = count + (de ? " Treffer" : " results");
  });
}

// Let keyboard users scroll wide rate tables even in browsers that skip them.
for (const table of document.querySelectorAll("article table")) {
  table.tabIndex = 0;
}
