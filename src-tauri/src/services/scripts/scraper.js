(() => {
  const state = window.__xiaomiNoteExporterState || {
    running: false,
    completed: false,
    lastError: "",
  };
  window.__xiaomiNoteExporterState = state;

  if (state.completed || state.running) {
    return;
  }
  state.running = true;
  state.lastError = "";

  const sessionId = "__SESSION_ID__";
  const exportImages = __EXPORT_IMAGES__;

  // Mi Cloud keeps every opened note in memory until the tab runs out of it,
  // so the page is reloaded regularly and the export continues where it stopped.
  const RELOAD_AFTER_NOTES = 300;
  const MIN_NOTES_BEFORE_RELOAD = 20;
  const MAX_HEAP_USAGE = 0.5;
  const RECENT_KEYS_LIMIT = 20;
  const MAX_OPEN_ATTEMPTS = 10;

  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  const resolveInvoke = async (timeoutMs = 30000) => {
    const started = Date.now();
    while (Date.now() - started < timeoutMs) {
      if (
        window.__TAURI__ &&
        window.__TAURI__.core &&
        typeof window.__TAURI__.core.invoke === "function"
      ) {
        return (cmd, payload) => window.__TAURI__.core.invoke(cmd, payload);
      }
      if (
        window.__TAURI_INTERNALS__ &&
        typeof window.__TAURI_INTERNALS__.invoke === "function"
      ) {
        return (cmd, payload) =>
          window.__TAURI_INTERNALS__.invoke(cmd, payload);
      }
      await sleep(100);
    }
    throw new Error("Tauri invoke bridge unavailable");
  };

  const waitFor = async (predicate, timeoutMs, intervalMs = 250) => {
    const started = Date.now();
    while (Date.now() - started < timeoutMs) {
      if (predicate()) {
        return true;
      }
      await sleep(intervalMs);
    }
    return false;
  };

  const parseTotal = () => {
    const totalNode = document.querySelector("div[class*='note-count-select']");
    if (!totalNode) return 0;
    const digits = (totalNode.textContent || "").replace(/\D/g, "");
    const parsed = Number.parseInt(digits, 10);
    return Number.isFinite(parsed) ? parsed : 0;
  };

  const classNameIncludes = (element, fragment) => {
    if (!element || !fragment) return false;
    const cls =
      typeof element.className === "string"
        ? element.className
        : String(element.className || "");
    return cls.includes(fragment);
  };

  const getCards = (container) => {
    if (!container) return [];
    return Array.from(container.querySelectorAll("div"))
      .filter((node) => node instanceof HTMLElement)
      .filter((node) => {
        const cls =
          typeof node.className === "string"
            ? node.className
            : String(node.className || "");
        return cls.split(/\s+/).some((token) => token.startsWith("note-item"));
      });
  };

  const findOpenCard = (container, cards) => {
    const openMarker = container.querySelector("div[class*='open']");
    if (openMarker instanceof HTMLElement) {
      const owner = cards.find(
        (card) => card === openMarker || card.contains(openMarker),
      );
      if (owner) {
        return owner;
      }
    }
    return cards.find((card) => classNameIncludes(card, "open")) || null;
  };

  const resolveTargetCard = (currentCard, cards, isFirstNote) => {
    if (!cards.length) return null;

    if (isFirstNote) {
      return currentCard || cards[0];
    }

    return cards[cards.indexOf(currentCard) + 1] || null;
  };

  const isCardOpen = (card) => {
    if (!(card instanceof HTMLElement)) return false;
    if (classNameIncludes(card, "open")) return true;
    return !!card.querySelector("div[class*='open']");
  };

  const extractCreatedString = (card) => {
    if (!card) return "";
    const candidate = card.querySelector("div:nth-child(2) div:nth-child(1)");
    return (candidate?.textContent || "").trim();
  };

  const normalizeNoteId = (value) => {
    if (value === null || value === undefined) return "";
    const raw = String(value).trim();
    if (!raw) return "";

    const directMatch = raw.match(/^[A-Za-z0-9_-]{10,}$/);
    if (directMatch) {
      return directMatch[0];
    }

    const pathMatch = raw.match(/\/note\/note\/([A-Za-z0-9_-]{10,})/i);
    if (pathMatch) {
      return pathMatch[1];
    }

    return "";
  };

  const findNoteIdInObject = (value, depth = 0, seen = new Set()) => {
    if (depth > 5 || value === null || value === undefined) {
      return "";
    }

    if (typeof value === "string" || typeof value === "number") {
      return normalizeNoteId(value);
    }

    if (typeof value !== "object") {
      return "";
    }

    if (seen.has(value)) {
      return "";
    }
    seen.add(value);

    if (Array.isArray(value)) {
      for (const item of value) {
        const found = findNoteIdInObject(item, depth + 1, seen);
        if (found) return found;
      }
      return "";
    }

    for (const [key, nested] of Object.entries(value)) {
      const keyNormalized = key.toLowerCase();
      if (
        keyNormalized === "id" ||
        keyNormalized === "noteid" ||
        keyNormalized === "entryid"
      ) {
        const found = normalizeNoteId(nested);
        if (found) return found;
      }
    }

    const preferredKeys = [
      "note",
      "entry",
      "item",
      "props",
      "memoizedProps",
      "pendingProps",
      "children",
    ];

    for (const key of preferredKeys) {
      if (!(key in value)) continue;
      const found = findNoteIdInObject(value[key], depth + 1, seen);
      if (found) return found;
    }

    return "";
  };

  const extractNoteId = (card) => {
    if (!(card instanceof HTMLElement)) {
      return "";
    }

    const dataSetCandidates = [
      card.dataset.noteId,
      card.dataset.noteid,
      card.dataset.id,
      card.dataset.entryId,
      card.dataset.entryid,
    ];
    for (const candidate of dataSetCandidates) {
      const normalized = normalizeNoteId(candidate);
      if (normalized) return normalized;
    }

    const attributeCandidates = [
      "data-note-id",
      "data-noteid",
      "data-id",
      "data-entry-id",
      "note-id",
      "noteid",
      "id",
    ];
    for (const attributeName of attributeCandidates) {
      const normalized = normalizeNoteId(card.getAttribute(attributeName));
      if (normalized) return normalized;
    }

    const linkedNode = card.querySelector("a[href*='/note/note/']");
    if (linkedNode instanceof HTMLAnchorElement) {
      const normalized = normalizeNoteId(linkedNode.href);
      if (normalized) return normalized;
    }

    const internalKeys = Object.keys(card).filter(
      (key) =>
        key.startsWith("__reactProps$") ||
        key.startsWith("__reactFiber$") ||
        key.startsWith("__vueParentComponent"),
    );
    for (const key of internalKeys) {
      const found = findNoteIdInObject(card[key]);
      if (found) return found;
    }

    return "";
  };

  // Note IDs are used when every card has its own, otherwise the card text.
  const getCardKeys = (cards) => {
    const ids = cards.map(extractNoteId);
    return cards.map((card, index) => {
      const id = ids[index];
      if (id && ids.indexOf(id) === ids.lastIndexOf(id)) {
        return `id:${id}`;
      }
      return `text:${(card.textContent || "").trim()}`;
    });
  };

  // Returns the newest exported note that is currently in the list.
  const findExportedCard = (cards, exportedKeys, acceptOlder) => {
    const keys = getCardKeys(cards);
    const oldest = acceptOlder ? 0 : exportedKeys.length - 1;
    for (let i = exportedKeys.length - 1; i >= oldest; i -= 1) {
      const key = exportedKeys[i];
      const index = keys.findIndex((candidate, position) => {
        if (candidate !== key) return false;
        // identical texts are possible, so the previous note has to match too
        return (
          key.startsWith("id:") ||
          i === 0 ||
          keys[position - 1] === exportedKeys[i - 1]
        );
      });
      if (index >= 0) return { card: cards[index], keyIndex: i };
    }
    return null;
  };

  // The list loads more notes as it is scrolled, so the end is only reached
  // when neither the position nor the height changes for a while.
  const scrollList = async (list, top) => {
    const previousTop = list.scrollTop;
    const previousHeight = list.scrollHeight;
    list.scrollTop = top;
    await sleep(150);
    return waitFor(
      () =>
        list.scrollTop !== previousTop || list.scrollHeight !== previousHeight,
      5000,
      100,
    );
  };

  const scanForCard = async (list, find, maxTop = Infinity) => {
    while (true) {
      const found = find(getCards(list));
      if (found) return found;
      if (list.scrollTop >= maxTop) return null;
      const step = Math.max(list.clientHeight * 0.6, 96);
      if (!(await scrollList(list, list.scrollTop + step))) return null;
    }
  };

  const findLastExportedCard = async (list, { exportedKeys, scrollTop }) => {
    if (!exportedKeys.length) return null;
    const findLast = (cards) => findExportedCard(cards, exportedKeys, false);
    const findRecent = (cards) => findExportedCard(cards, exportedKeys, true);
    const screen = Math.max(list.clientHeight, 96);
    const nearbyTop = Math.max(0, scrollTop - screen * 3);
    const nearbyBottom = scrollTop + screen * 5;

    // the last note may have been moved or deleted in the meantime,
    // so an older one close to the saved position is the next best match
    for (const [find, top, bottom] of [
      [findLast, nearbyTop, nearbyBottom],
      [findRecent, nearbyTop, nearbyBottom],
      [findLast, 0, Infinity],
      [findRecent, 0, Infinity],
    ]) {
      if (list.scrollTop > top) {
        list.scrollTop = top;
        await sleep(300);
      }
      while (list.scrollTop < top - 1) {
        if (!(await scrollList(list, top))) break;
      }
      const found = await scanForCard(list, find, bottom);
      if (found) return found;
    }
    return null;
  };

  const shouldReload = (notesSinceLoad) => {
    if (notesSinceLoad >= RELOAD_AFTER_NOTES) return true;
    // only available in Chromium based webviews
    const memory = window.performance.memory;
    return (
      notesSinceLoad >= MIN_NOTES_BEFORE_RELOAD &&
      !!memory &&
      memory.usedJSHeapSize > memory.jsHeapSizeLimit * MAX_HEAP_USAGE
    );
  };

  const getImageSrc = (img) => {
    if (!(img instanceof HTMLImageElement)) return "";
    return img.currentSrc || img.src || "";
  };

  const isRealImageLoaded = (img) => {
    if (!(img instanceof HTMLImageElement)) return false;
    const src = getImageSrc(img);
    if (!src || src.startsWith("data:image/svg+xml")) return false;
    return img.complete === true && (img.naturalWidth || 0) > 0;
  };

  const waitForImageReady = async (img, timeoutMs = 3000) => {
    const started = Date.now();
    while (Date.now() - started < timeoutMs) {
      if (isRealImageLoaded(img)) {
        return true;
      }
      await sleep(120);
    }
    return isRealImageLoaded(img);
  };

  const waitUntilImagesAreReady = async (images, perItemTimeoutMs = 3000) => {
    for (const img of images) {
      const ok = await waitForImageReady(img, perItemTimeoutMs);
      if (!ok) {
        return false;
      }
    }
    return true;
  };

  const collectImages = async (invoke, container) => {
    if (!exportImages || !container) {
      return [];
    }

    const images = [];
    const initialImageNodes = Array.from(
      container.querySelectorAll(".image-view img"),
    );
    if (initialImageNodes.length > 0) {
      const allLoaded = await waitUntilImagesAreReady(initialImageNodes, 3000);
      if (!allLoaded) {
        console.warn(
          "Some images did not finish loading in time, proceeding with what is available",
          {
            initialCount: initialImageNodes.length,
            loadedCount: initialImageNodes.filter(isRealImageLoaded).length,
          },
        );
      }
    }

    const imageNodes = Array.from(
      container.querySelectorAll(".image-view img"),
    );
    const cookieHeader = document.cookie || "";
    for (const [position, img] of imageNodes.entries()) {
      if (!isRealImageLoaded(img)) {
        const ready = await waitForImageReady(img, 1500);
        if (!ready) {
          continue;
        }
      }

      const src = getImageSrc(img);
      if (!src || src.startsWith("data:")) {
        continue;
      }

      try {
        const base64 = await invoke("download_scrape_image", {
          sourceUrl: src,
          cookieHeader: cookieHeader || null,
        });
        if (!base64) continue;
        images.push({ dataBase64: base64, position });
      } catch (e) {
        console.error("Failed to fetch image", { src }, e);
      }
    }

    return images;
  };

  const run = async () => {
    let invoke = null;

    try {
      invoke = await resolveInvoke();

      const ready = await waitFor(() => {
        const spinner = document.querySelector("div[id*='spinner']");
        const spinnerHidden =
          !spinner || window.getComputedStyle(spinner).display === "none";
        const createButton = document.querySelector(
          "button[class*='btn-create']",
        );
        return spinnerHidden && !!createButton;
      }, 300000);

      if (!ready) {
        throw new Error(
          "Timeout waiting for Xiaomi Notes page. Sign in might be incomplete.",
        );
      }

      const listContainer = document.querySelector(
        "div[class*='note-list-items']",
      );
      if (!listContainer) {
        throw new Error("Could not find note list container.");
      }

      const resumePoint = await invoke("get_scrape_resume_point", {
        sessionId,
      });
      let processed = resumePoint.notesCount;
      let total = resumePoint.totalNotes;
      let resumeFrom = null;

      if (processed > 0) {
        if (processed < total) {
          await waitFor(() => getCards(listContainer).length > 0, 30000);
          resumeFrom = await findLastExportedCard(listContainer, resumePoint);
          if (!resumeFrom) {
            throw new Error(
              `Could not find the last exported note after reloading the page. Exported ${processed} of ${total} notes.`,
            );
          }
        }
      } else {
        total = parseTotal();
        if (total <= 0) {
          total = getCards(listContainer).length;
        }
        if (total <= 0) {
          throw new Error("No notes found for export.");
        }

        await invoke("report_export_total", { sessionId, total });
      }

      let notesSinceLoad = 0;
      let guard = 0;
      let exportedKeys = resumePoint.exportedKeys;
      let scrollTop = resumePoint.scrollTop;
      let positionLost = false;
      let openAttempts = 0;
      let noTargetRetries = 0;

      while (processed < total && guard < total * 16) {
        const cards = getCards(listContainer);
        const isFirstNote = exportedKeys.length === 0;

        // The open card is the last exported note, except after a reload (Mi Cloud
        // opens the first note), a failed click, or when it is no longer rendered.
        let currentCard =
          resumeFrom || positionLost
            ? null
            : findOpenCard(listContainer, cards);
        if (resumeFrom && cards.includes(resumeFrom.card)) {
          currentCard = resumeFrom.card;
        }
        if (!currentCard && !isFirstNote) {
          resumeFrom =
            findExportedCard(cards, exportedKeys, true) ||
            (await findLastExportedCard(listContainer, {
              exportedKeys,
              scrollTop,
            }));
          if (!resumeFrom) {
            throw new Error(
              `Lost the position in the note list. Exported ${processed} of ${total} notes.`,
            );
          }
          positionLost = false;
          continue;
        }
        const target = resolveTargetCard(currentCard, cards, isFirstNote);

        if (!target) {
          noTargetRetries += 1;
          const waitMs = Math.min(1200, 200 + noTargetRetries * 150);
          await sleep(waitMs);

          if (noTargetRetries < 4) {
            continue;
          }

          const fallbackHeight =
            cards.length > 0
              ? Math.max(
                  Math.floor(
                    cards[cards.length - 1].getBoundingClientRect().height *
                      0.8,
                  ),
                  96,
                )
              : Math.max(Math.floor(listContainer.clientHeight * 0.25), 96);

          listContainer.scrollBy(0, fallbackHeight);
          noTargetRetries = 0;
          await sleep(300);
          guard += 1;
          continue;
        }
        noTargetRetries = 0;

        if (resumeFrom) {
          const targetKey = getCardKeys(cards)[cards.indexOf(target)];
          const keyIndex = exportedKeys.indexOf(
            targetKey,
            resumeFrom.keyIndex + 1,
          );
          if (keyIndex >= 0) {
            // already exported, move past it without opening it again
            resumeFrom = { card: target, keyIndex };
            listContainer.scrollBy(0, target.getBoundingClientRect().height);
            await sleep(100);
            continue;
          }
        }

        target.click();
        const opened = await waitFor(() => isCardOpen(target), 5000, 120);
        if (!opened) {
          openAttempts += 1;
          if (openAttempts >= MAX_OPEN_ATTEMPTS) {
            throw new Error(
              `Could not open the next note. Exported ${processed} of ${total} notes.`,
            );
          }
          // the click may still go through later, so do not rely on the open card
          resumeFrom = null;
          positionLost = true;
          await sleep(250);
          continue;
        }
        openAttempts = 0;
        resumeFrom = null;
        positionLost = false;
        await sleep(240);

        const currentCards = getCards(listContainer);
        const listKey =
          getCardKeys(currentCards)[currentCards.indexOf(target)] ||
          getCardKeys([target])[0];
        scrollTop = listContainer.scrollTop;
        const createdString = extractCreatedString(target);
        const noteId = extractNoteId(target);
        const cookieHeader = document.cookie || "";
        const contentReady = await waitFor(
          () => !!document.querySelector("div[class*='pm-container']"),
          5000,
          120,
        );
        const titleReady = await waitFor(
          () => !!document.querySelector("div[class*='origin-title'] > div"),
          3000,
          120,
        );

        const titleNode = titleReady
          ? document.querySelector("div[class*='origin-title'] > div")
          : null;
        const noteContainer = contentReady
          ? document.querySelector("div[class*='pm-container']")
          : null;

        const unsupported = !noteContainer;
        const title = (titleNode?.textContent || "").trim();
        const content = unsupported
          ? ""
          : (noteContainer.innerText || "").trim();
        const images = await collectImages(invoke, noteContainer);
        const contentHtml = unsupported ? "" : noteContainer.innerHTML || "";

        await invoke("append_scraped_note", {
          sessionId,
          note: {
            title,
            content,
            contentHtml,
            createdString,
            noteId: noteId || null,
            cookieHeader: cookieHeader || null,
            unsupported,
            images,
            listKey,
            listScrollTop: scrollTop,
          },
        });

        processed += 1;
        exportedKeys = [...exportedKeys, listKey].slice(-RECENT_KEYS_LIMIT);
        notesSinceLoad += 1;
        if (processed < total && shouldReload(notesSinceLoad)) {
          window.location.reload();
          return;
        }
        listContainer.scrollBy(0, target.getBoundingClientRect().height);
        await sleep(420);
      }

      await invoke("finish_scrape", { sessionId });
      state.completed = true;
      state.lastError = "";
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      state.lastError = message;
      console.error("Scrape failed", { message });
      try {
        if (invoke) {
          await invoke("fail_scrape", { sessionId, message });
        } else {
          const lateInvoke = await resolveInvoke(2000);
          await lateInvoke("fail_scrape", { sessionId, message });
        }
      } catch (_) {}
    } finally {
      state.running = false;
    }
  };

  void run();
})();
