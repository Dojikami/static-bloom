"use strict";

const tier = document.querySelector("#tier");
const result = document.querySelector("#result");
if (tier) {
  const cards = [...document.querySelectorAll(".arm")];
  const buttons = document.querySelectorAll(".filters button");
  tier.closest(".tools").hidden = false;
  function filter(type) {
    for (const button of buttons) {
      button.setAttribute("aria-pressed", String(button.textContent === type));
    }
    for (const card of cards) {
      card.hidden = type !== "All" && card.dataset.kind !== type;
    }
    result.textContent = cards.filter(card => !card.hidden).length + " weapons · Tier " + (Number(tier.value) + 1);
  }
  for (const button of buttons) {
    button.addEventListener("click", () => filter(button.textContent));
  }
  function updateDamage() {
    for (const cell of document.querySelectorAll("[data-tiers]")) {
      cell.textContent = cell.dataset.tiers.split("|")[tier.value];
    }
    filter(document.querySelector('[aria-pressed="true"]').textContent);
  }
  tier.addEventListener("change", updateDamage);
  updateDamage();
}

const search = document.querySelector("input[type=search]");
if (search) {
  const groups = document.querySelectorAll(".gear");
  search.hidden = false;
  function showMatches() {
    const query = search.value.trim().toLowerCase();
    let count = 0;
    for (const group of groups) {
      let shown = 0;
      for (const row of group.querySelectorAll("dl div")) {
        const data = [...row.children].map(el => el.textContent).join(" ").toLowerCase();
        row.hidden = !data.includes(query);
        if (!row.hidden) shown++;
      }
      count += shown;
      group.hidden = shown === 0;
    }
    result.textContent = !query ? "" : count === 1 ? "1 matching upgrade" :
      count ? count + " matching upgrades" : "No matches. Try “dash”, “crit” or “Bloom”.";
  }
  search.addEventListener("input", showMatches);
  for (const jump of document.querySelectorAll(".jump a")) {
    jump.addEventListener("click", () => {
      search.value = "";
      showMatches();
    });
  }
  showMatches();
}
