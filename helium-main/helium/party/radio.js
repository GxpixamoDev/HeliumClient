export function setupRadio(tell) {
  const el = (id) => document.getElementById(id);
  const audio = el("radioAudio"),
    select = el("radioStations"),
    form = el("radioForm");
  const name = el("radioName"),
    url = el("radioUrl"),
    status = el("radioStatus");
  let list = [];
  function play(value) {
    audio.src = value.url;
    status.textContent = "Connecting to " + value.name + "…";
    audio.play().catch((error) => {
      if (error.name !== "AbortError")
        status.textContent =
          "The station could not play. Check its stream URL.";
    });
  }
  audio.addEventListener("playing", () => {
    status.textContent =
      "Playing " + (list.find((s) => s.url === audio.src)?.name || name.value);
  });
  audio.addEventListener("error", () => {
    if (audio.hasAttribute("src"))
      status.textContent = "The station could not play. Check its stream URL.";
  });
  form.onsubmit = (event) => {
    event.preventDefault();
    tell("radioSave", { station: { name: name.value, url: url.value } });
  };
  select.onchange = () => {
    const entry = list[select.selectedIndex];
    if (entry) {
      name.value = entry.name;
      url.value = entry.url;
    }
  };
  el("radioPlay").onclick = () => {
    const item = list[select.selectedIndex];
    if (item) play(item);
  };
  el("radioRemove").onclick = () => {
    const entry = list[select.selectedIndex];
    if (entry) tell("radioRemove", { station: entry });
  };
  el("radioStop").onclick = () => {
    audio.pause();
    audio.removeAttribute("src");
    audio.load();
    status.textContent = "Stopped.";
  };
  return (items) => {
    const selected = url.value || select.value;
    list = items;
    select.replaceChildren(...list.map((s) => new Option(s.name, s.url)));
    if (list.some((s) => s.url === selected)) select.value = selected;
    for (const id of ["radioPlay", "radioRemove", "radioStations"])
      el(id).disabled = !list.length;
    if (list.length) select.onchange();
    else {
      name.value = "";
      url.value = "";
    }
  };
}
