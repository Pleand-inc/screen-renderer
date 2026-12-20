(globalThis.reader ??= (() => {
  const fieldsWithAText =
    "textarea, input:not([type=checkbox], [type=radio], [type=hidden], [type=range], [type=color], [type=file], [type=image])";
  const canBePressed = [
    "a[href]",
    "button",
    "input",
    "select",
    "textarea",
    "summary",
    "label",
    ...[
      "button",
      "link",
      "tab",
      "menuitem",
      "option",
      "checkbox",
      "radio",
      "switch",
    ].map((role) => `[role=${role}]`),
  ].join(", ");
  const read = [];
  const pressed = [];

  const inOneLine = (text) => (text ?? "").replaceAll(/\s+/g, " ").trim();

  const nameOf = (element) => inOneLine(element.textContent).slice(0, 40);

  const rounded = ({ top, left, width, height }) => ({
    top: Math.round(top),
    left: Math.round(left),
    width: Math.round(width),
    height: Math.round(height),
  });

  function whenNothingMoves(longest) {
    return new Promise((resolve) => {
      let quiet = setTimeout(done, 100);
      const limit = setTimeout(done, longest);
      const observer = new MutationObserver(() => {
        clearTimeout(quiet);
        quiet = setTimeout(done, 100);
      });
      function done() {
        observer.disconnect();
        clearTimeout(quiet);
        clearTimeout(limit);
        resolve(true);
      }
      observer.observe(document, {
        attributes: true,
        characterData: true,
        childList: true,
        subtree: true,
      });
    });
  }

  async function rest(longest) {
    const begun = performance.now();
    const late = new Promise((resolve) => setTimeout(resolve, longest));
    await Promise.race([document.fonts.ready, late]);
    return whenNothingMoves(Math.max(0, begun + longest - performance.now()));
  }

  function endTheAnimations() {
    for (const animation of document.getAnimations())
      if (
        animation.playbackRate === 0 ||
        animation.effect?.getComputedTiming().endTime === Infinity
      )
        animation.cancel();
      else animation.finish();
  }

  function hideTheCaret() {
    if (globalThis.hidingTheCaret !== undefined) return;
    globalThis.hidingTheCaret = new CSSStyleSheet();
    hidingTheCaret.replaceSync("* { caret-color: transparent !important }");
    document.adoptedStyleSheets.push(hidingTheCaret);
  }

  function scrollsInTheWindow(element) {
    return (
      element.clientHeight > innerHeight / 2 &&
      element.scrollHeight > element.clientHeight + 1 &&
      (element === document.documentElement ||
        ["auto", "scroll"].includes(getComputedStyle(element).overflowY))
    );
  }

  function still() {
    hideTheCaret();
    endTheAnimations();
    const elements = [...document.querySelectorAll("*")];
    const feet = elements
      .filter((element) => element.checkVisibility())
      .map((element) => element.getBoundingClientRect())
      .filter(({ width, height }) => width > 0 && height > 0)
      .map(({ bottom }) => bottom);
    const foot = feet.reduce((most, one) => Math.max(most, one), 1);
    return {
      height: Math.min(innerHeight, Math.ceil(foot)),
      is_too_high: elements.some(scrollsInTheWindow),
    };
  }

  function facts(requested) {
    const { href, origin, pathname, search } = location;
    const asked = new URL(requested, origin);
    const isTheSame =
      origin === asked.origin &&
      pathname === asked.pathname &&
      search === asked.search;
    return {
      title: document.title,
      ended_at: isTheSame
        ? null
        : href.startsWith(`${asked.origin}/`)
          ? pathname + search
          : href,
    };
  }

  function ownLettersOf(element) {
    const letters = [];
    for (const node of element.childNodes)
      if (node.nodeType === Node.TEXT_NODE)
        for (const { 0: letter, index } of node.data.matchAll(/[^]/gu))
          letters.push({ letter, node, start: index, end: index + letter.length });
      else if (node.nodeType === Node.ELEMENT_NODE)
        letters.push({ letter: " " });
    return letters;
  }

  function wordsOf(element) {
    const words = [];
    let word;
    for (const { letter, node, start, end } of ownLettersOf(element))
      if (/\s/.test(letter)) word = undefined;
      else {
        if (word === undefined) {
          word = { text: "", first: { node, start } };
          words.push(word);
        }
        word.text += letter;
        word.last = { node, end };
      }
    return words;
  }

  function ownTextOf(element) {
    if (element.matches(fieldsWithAText))
      return inOneLine(element.value || element.placeholder);
    if (element.localName === "select")
      return inOneLine(element.selectedOptions[0]?.textContent);
    return wordsOf(element)
      .map(({ text }) => text)
      .join(" ");
  }

  function standsInALine(node) {
    return (
      node.nodeType === Node.TEXT_NODE ||
      (node.nodeType === Node.ELEMENT_NODE &&
        node.localName !== "svg" &&
        getComputedStyle(node).display.startsWith("inline"))
    );
  }

  function linesOf(rects) {
    const lines = [];
    const sorted = rects
      .filter(({ width }) => width > 0)
      .toSorted((one, other) => one.top - other.top);
    for (const rect of sorted) {
      const last = lines.at(-1);
      if (last === undefined || (rect.top + rect.bottom) / 2 > last[0].bottom)
        lines.push([rect]);
      else last.push(rect);
    }
    return lines;
  }

  function linesOfTheTextIn(element, own) {
    if (own === "" || element.matches(`select, ${fieldsWithAText}`))
      return { characters: 0, lines: 0 };
    const nodes = [...element.childNodes].filter(standsInALine);
    const rects = nodes.flatMap((node) => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return [...range.getClientRects()];
    });
    const text = nodes.map(({ textContent }) => textContent).join("");
    return { characters: inOneLine(text).length, lines: linesOf(rects).length };
  }

  function borderOf(styles) {
    const sides = ["top", "right", "bottom", "left"].map((side) =>
      styles.getPropertyValue(`border-${side}-width`) === "0px"
        ? "none"
        : styles.getPropertyValue(`border-${side}`),
    );
    return (new Set(sides).size === 1 ? sides.slice(0, 1) : sides).join(" / ");
  }

  function valueOf(styles, name) {
    if (name === "border") return borderOf(styles);
    const value = styles.getPropertyValue(name);
    return ["margin", "grid-template-columns"].includes(name)
      ? value.replaceAll(
          /[\d.]+px/g,
          (pixels) => `${Math.round(parseFloat(pixels))}px`,
        )
      : value;
  }

  function pixelsOutOfTheElementAround(element, { position, display }) {
    let around = element.parentElement;
    while (around !== null && getComputedStyle(around).display === "contents")
      around = around.parentElement;
    if (
      around === null ||
      display === "contents" ||
      ["absolute", "fixed"].includes(position)
    )
      return 0;
    const inner = element.getBoundingClientRect();
    const outer = around.getBoundingClientRect();
    return Math.max(inner.right - outer.right, outer.left - inner.left);
  }

  function overflowOf(element, { styles, holdsOneThatOverflows }) {
    const wider =
      styles.display === "inline" || holdsOneThatOverflows
        ? 0
        : element.scrollWidth - element.clientWidth;
    const most = Math.round(
      Math.max(wider, pixelsOutOfTheElementAround(element, styles)),
    );
    return most > 1 ? most : 0;
  }

  function headingIn(element) {
    const headings = ":is(h1, h2, h3, h4, h5, h6)";
    return element.querySelector(
      `:scope > ${headings}, :scope > :is(div, header):first-child > ${headings}`,
    );
  }

  function elementsLaidOutIn(element) {
    return ["svg", "select"].includes(element.localName)
      ? []
      : [...element.children].filter(
          (child) =>
            child.checkVisibility() ||
            getComputedStyle(child).display === "contents",
        );
  }

  function elements(names) {
    const found = [];
    read.length = 0;
    const add = (element, parent, above) => {
      const styles = getComputedStyle(element);
      const title = headingIn(element);
      const heading = title === null ? above : nameOf(title);
      const own = ownTextOf(element);
      const place = read.push(element) - 1;
      const told = {
        parent,
        tag: element.localName,
        heading,
        text: nameOf(element) || own.slice(0, 40),
        own,
        place: rounded(element.getBoundingClientRect()),
        ...linesOfTheTextIn(element, own),
        styles: names.map((name) => valueOf(styles, name)),
      };
      found.push(told);
      const holdsOneThatOverflows = elementsLaidOutIn(element)
        .map((child) => add(child, place, heading))
        .includes(true);
      told.overflow = overflowOf(element, { styles, holdsOneThatOverflows });
      return holdsOneThatOverflows || told.overflow > 0;
    };
    add(document.body, null, "");
    return found;
  }

  function placeOfTheLine(rects) {
    const left = Math.min(...rects.map((rect) => rect.left));
    const top = Math.min(...rects.map((rect) => rect.top));
    const right = Math.max(...rects.map((rect) => rect.right));
    const bottom = Math.max(...rects.map((rect) => rect.bottom));
    return rounded({ left, top, width: right - left, height: bottom - top });
  }

  function placesOfWords({ element: place, from, to }) {
    const element = read[place];
    if (element.matches(`select, ${fieldsWithAText}`))
      return [rounded(element.getBoundingClientRect())];
    const words = wordsOf(element);
    const [first, last] = [words[from]?.first, words[to - 1]?.last];
    if (first === undefined || last === undefined) return [];
    const range = document.createRange();
    range.setStart(first.node, first.start);
    range.setEnd(last.node, last.end);
    return linesOf([...range.getClientRects()]).map(placeOfTheLine);
  }

  function isOneThatCanBePressed(element) {
    const { width, height } = element.getBoundingClientRect();
    if (width === 0 || height === 0 || element.matches(":disabled"))
      return false;
    const above = element.parentElement;
    const hasTheHand = (one) => getComputedStyle(one).cursor === "pointer";
    return (
      element.matches(canBePressed) ||
      (element.hasAttribute("tabindex") && element.tabIndex >= 0) ||
      (hasTheHand(element) && (above === null || !hasTheHand(above)))
    );
  }

  function pressable(names) {
    pressed.length = 0;
    pressed.push(
      ...[...document.body.querySelectorAll("*")].filter(isOneThatCanBePressed),
    );
    return pressed.map((element, index) => ({
      tag: element.localName,
      text: nameOf(element) || ownTextOf(element).slice(0, 40),
      place: rounded(element.getBoundingClientRect()),
      styles: stylesOf(index, names),
    }));
  }

  function stylesOf(index, names) {
    const styles = getComputedStyle(pressed[index]);
    return names.map((name) => valueOf(styles, name));
  }

  function elementsOfThePressable() {
    return pressed.map((element) => {
      const index = read.indexOf(element);
      return index === -1 ? null : index;
    });
  }

  function middleOf(index) {
    const element = pressed[index];
    const { left, top, width, height } = element.getBoundingClientRect();
    const [x, y] = [left + width / 2, top + height / 2];
    const shown = document.elementFromPoint(x, y);
    return { x, y, is_covered: !element.contains(shown) };
  }

  return {
    rest,
    still,
    facts,
    elements,
    places: (asked) => asked.map(placesOfWords),
    pressable,
    stylesOf,
    elementsOfThePressable,
    middleOf,
  };
})())
