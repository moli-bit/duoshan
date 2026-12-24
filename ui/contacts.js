(onClose) => {
  // Keep references to conversation rows only while the directory is open.
  const panelSelector = '.imContainer .componentsLeftPanelwrapper';
  const rowSelector = '.conversationConversationItemwrapper';
  const titleSelector = '.conversationConversationItemtitle';
  const collator = new Intl.Collator('zh-CN-u-co-pinyin', { sensitivity: 'base', numeric: true });
  const letters = 'ABCDEFGHJKLMNOPQRSTWXYZ';
  // ICU's pinyin collation uses these index boundaries before each initial.
  const starts = [...letters].map(letter => '\uFDD0' + letter);
  const normalize = s => s.normalize('NFKC').trim().toLowerCase();
  function initial(name) {
    const ch = String.fromCodePoint(name.codePointAt(0));
    const latin = ch.normalize('NFKD')[0];
    if (/^[a-z]$/i.test(latin)) return latin.toUpperCase();
    if (!/\p{Script=Han}/u.test(ch)) return '#';
    return letters[starts.findLastIndex(start => collator.compare(ch, start) >= 0)] || 'A';
  }
  function describe(row) {
    const name = row.querySelector(titleSelector)?.textContent.trim();
    if (!name) return null;
    const groupIcon = row.querySelector('.commonConversationIconnoDrag');
    const avatar = groupIcon || row.querySelector('.commonIMAvataravatarContainer');
    if (!avatar) return null;
    const image = avatar.matches('img') ? avatar : avatar.querySelector('img');
    return { row, name, group: !!groupIcon, image, first: initial(name) };
  }
  function same(a, b) {
    return a && b && a.row === b.row && a.name === b.name && a.group === b.group;
  }
  function portrait(entry, size) {
    const holder = document.createElement('span');
    holder.className = 'portrait';
    holder.setAttribute('aria-hidden', 'true');
    holder.textContent = String.fromCodePoint(entry.name.codePointAt(0)).toUpperCase();
    const source = entry.image;
    // Draw the decoded avatar as-is. Never copy URLs, request images or export pixels.
    if (source?.complete && source.naturalWidth && source.naturalHeight) {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = Math.ceil(size * Math.min(2, window.devicePixelRatio || 1));
      const side = Math.min(source.naturalWidth, source.naturalHeight);
      const ctx = canvas.getContext('2d');
      if (ctx) {
        ctx.drawImage(source, (source.naturalWidth - side) / 2, (source.naturalHeight - side) / 2,
          side, side, 0, 0, canvas.width, canvas.height);
        holder.replaceChildren(canvas);
      }
    }
    return holder;
  }

  const markup = `
    <style>
      :host { all: initial; position: fixed; inset: 0; z-index: 2147483647; }
      * { box-sizing: border-box; }
      [hidden] { display: none !important; }
      dialog {
        --paper: #252632; --list: #20212d; --field: #323440; --line: #373844;
        --text: #f4f4f6; --muted: #a7aab6; --hover: #ffffff10; --accent: #19ac76;
        --placeholder: #3c3e4b; --portrait: #1e5247; --letter: #8ce9bf;
        color-scheme: dark; color: var(--text); background: var(--paper);
        position: fixed; inset: 0; width: 100%; max-width: none; height: 100%; max-height: none;
        margin: 0; padding: 0; border: 0; overflow: hidden; user-select: none;
        font: 14px/1.45 "Microsoft YaHei UI", "Microsoft YaHei", sans-serif;
        text-align: left; letter-spacing: normal; direction: ltr;
      }
      dialog.light {
        --paper: #fafafa; --list: #ededf0; --field: #fafafa; --line: #dfdfe1;
        --text: #191919; --muted: #73767c; --hover: #0000000a; --accent: #13af78;
        --placeholder: #d6d8dc; --portrait: #d5ece3; --letter: #127251;
        color-scheme: light;
      }
      dialog[open] { display: grid; grid-template-columns: clamp(235px, 29vw, 300px) minmax(0, 1fr); }
      dialog::backdrop { background: transparent; }
      button, input { color: inherit; font: inherit; outline: none; border: 0; background: transparent; padding: 0; }
      button { display: flex; align-items: center; cursor: default; text-align: left; }
      button:hover { background-color: var(--hover); }
      button:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
      svg { width: 19px; height: 19px; stroke: currentColor; fill: none; stroke-width: 1.7;
        stroke-linecap: round; stroke-linejoin: round; flex-shrink: 0; }
      aside, main { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
      aside { background: var(--list); border-right: 1px solid var(--line); }
      header, .tools { display: flex; align-items: center; flex: 0 0 60px; border-bottom: 1px solid var(--line); }
      .tools { padding: 0 14px 0 10px; gap: 6px; }
      #back { width: 28px; height: 32px; justify-content: center; border-radius: 6px; }
      #back svg { width: 20px; height: 20px; }
      label { display: flex; flex: 1; align-items: center; min-width: 0; gap: 7px; border-radius: 7px;
        background: var(--field); color: var(--muted); height: 32px; padding: 0 9px; }
      label:focus-within { box-shadow: inset 0 0 0 1px var(--accent); }
      label svg { width: 16px; height: 16px; }
      input { flex: 1; min-width: 0; font-size: 13px; color: var(--text); caret-color: var(--accent); }
      input::placeholder { color: var(--muted); }
      #find, .contact { gap: 12px; width: 100%; padding: 8px 16px; min-height: 56px; }
      #find { min-height: 64px; border-bottom: 1px solid var(--line); }
      #find > svg { margin-left: auto; color: var(--muted); width: 15px; }
      .portrait, .find-icon { width: 38px; height: 38px; flex-shrink: 0; border-radius: 7px;
        overflow: hidden; display: grid; place-items: center; background: var(--portrait);
        color: var(--letter); font-size: 17px; }
      .find-icon { color: white; background: #f2a34d; }
      .find-icon svg { width: 24px; height: 24px; }
      canvas { width: 100%; height: 100%; display: block; min-width: 0; min-height: 0; }
      #directory, #detail { min-height: 0; overflow: auto; scrollbar-width: thin; overscroll-behavior: contain; }
      #directory { flex: 1; padding-bottom: 12px; }
      .section { height: 37px; font-size: 13px; width: 100%; padding: 0 16px; gap: 6px; }
      .section:not(:first-child) { border-top: 1px solid var(--line); }
      .section svg { width: 13px; height: 13px; color: var(--muted); stroke-width: 2.4; }
      .section[aria-expanded="true"] svg { transform: rotate(90deg); }
      .count { margin-left: auto; color: var(--muted); font-size: 12px; }
      .letter { color: var(--muted); font: 13px/26px "Segoe UI", sans-serif; padding-left: 17px; }
      .contact { font-size: 14px; }
      .contact[aria-pressed="true"] { background: var(--accent); color: white; }
      .contact[aria-pressed="true"]:focus-visible { outline-color: #ffffffaa; }
      .name { text-overflow: ellipsis; overflow: hidden; white-space: nowrap; }
      #directory p, #status { padding: 20px 12px; color: var(--muted); font-size: 13px; text-align: center; }
      #status { margin: 0; padding: 12px; }
      header { padding: 0 22px; font-size: 16px; gap: 8px; }
      #summary { margin-left: auto; font-size: 12px; color: var(--muted); }
      #picker { gap: 4px; padding: 5px 8px; border-radius: 6px; font-size: 13px; }
      #picker svg { width: 17px; height: 17px; }
      @media (max-width: 690px) { #summary { display: none; } #picker { margin-left: auto; } }
      #detail { flex: 1; padding: 0 25px 25px; }
      #profile { width: min(100%, 336px); margin: clamp(55px, 16vh, 165px) auto 0; }
      #identity { display: flex; gap: 20px; align-items: center; padding-bottom: 30px;
        border-bottom: 1px solid var(--line); }
      #identity .portrait { width: 76px; height: 76px; border-radius: 12px; font-size: 32px; }
      #identity div { min-width: 0; }
      h2 { font-size: 20px; line-height: 1.4; font-weight: 500; margin: 0; overflow-wrap: anywhere; user-select: text; }
      #kind { font-size: 13px; color: var(--muted); margin-top: 8px; }
      #message { margin: 30px auto; justify-content: center; gap: 7px; width: 154px; height: 39px;
        color: white; background: #08b65b; border-radius: 6px; font-size: 15px; }
      #message:hover { background: #08a654; }
      #message:active { background: #08964e; }
      #message:focus-visible { outline-offset: 3px; }
      #empty { height: 85%; display: flex; flex-direction: column; align-items: center;
        justify-content: center; gap: 16px; color: var(--muted); }
      #empty svg { color: var(--placeholder); width: 72px; height: 72px; stroke-width: 1.3; }
    </style>
    <dialog aria-label="通讯录">
      <aside>
        <div class="tools">
          <button id="back" title="返回聊天 (Esc)" aria-label="返回聊天">
            <svg viewBox="0 0 24 24"><path d="M15 5l-7 7 7 7"/></svg>
          </button>
          <label>
            <svg viewBox="0 0 24 24"><circle cx="10" cy="10" r="7"/><path d="m15 15 6 6"/></svg>
            <input type="search" aria-label="搜索联系人或群聊" placeholder="搜索联系人或群聊" autocomplete="off" spellcheck="false" autofocus>
          </label>
        </div>
        <button id="find" title="在抖音中查找好友">
          <span class="find-icon">
            <svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="4"/><path d="M2 20q0-6 7-6t7 6M19 8v6m-3-3h6"/></svg>
          </span>
          查找更多好友
          <svg viewBox="0 0 24 24"><path d="m9 5 7 7-7 7"/></svg>
        </button>
        <div id="directory" aria-label="当前会话"></div>
        <p id="status" role="status" hidden></p>
      </aside>
      <main>
        <header>通讯录<span id="summary"></span>
          <button id="picker" title="打开抖音的好友选择窗口">
            <svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="4"/><path d="M2 20q0-6 7-6t7 6M19 8v6m-3-3h6"/></svg>
            选择好友
          </button>
        </header>
        <div id="detail">
          <div id="profile" hidden>
            <div id="identity"><div><h2 dir="auto"></h2><div id="kind"></div></div></div>
            <button id="message" title="打开聊天">
              <svg viewBox="0 0 24 24"><path d="M22 11c0 5-4.5 9-10 9-1.3 0-2.6-.2-3.8-.6L4 21l1.1-3.6A8.4 8.4 0 0 1 2 11c0-4.8 4.5-8.7 10-8.7S22 6.2 22 11Z"/><path d="M8 11h.1m4 0h.1m4 0h.1" stroke-width="2.2"/></svg>
              发消息
            </button>
          </div>
          <div id="empty">
            <svg viewBox="0 0 24 24"><rect x="5" y="2" width="16" height="20" rx="3"/><path d="M3 7h4m-4 5h4m-4 5h4"/><circle cx="13.5" cy="9.5" r="2.5"/><path d="M9.5 17q0-3.5 4-3.5t4 3.5"/></svg>
            <span></span>
          </div>
        </div>
      </main>
    </dialog>`;

  let teardown;
  const isOpen = () => !!teardown;
  function close() {
    const dispose = teardown;
    teardown = undefined;
    dispose?.();
  }
  function leave() {
    if (!isOpen()) return;
    close();
    onClose?.();
  }
  function open() {
    if (isOpen() || !document.body) return;
    const host = document.createElement('div');
    host.id = 'duoshan-local-contacts';
    const root = host.attachShadow({ mode: 'open' });
    root.innerHTML = markup;
    const $ = selector => root.querySelector(selector);
    const dialog = $('dialog');
    const directory = $('#directory');
    const input = $('input');
    let panel, entries = [], selected, activeButton;
    let pending = 0;
    const collapsed = new Set();
    const items = new Map();

    function status(message) {
      $('#status').textContent = message;
      $('#status').hidden = !message;
    }
    function show(entry) {
      selected = entry;
      activeButton?.setAttribute('aria-pressed', 'false');
      activeButton = items.get(entry);
      activeButton?.setAttribute('aria-pressed', 'true');
      $('#profile').hidden = !entry;
      $('#empty').hidden = !!entry;
      $('#identity .portrait')?.remove();
      if (!entry) {
        $('#empty span').textContent = input.value.trim() ? '没有匹配的会话'
          : entries.length ? '请选择联系人或群聊' : '暂无已加载的会话';
        return;
      }
      $('#identity').prepend(portrait(entry, 76));
      $('h2').textContent = entry.name;
      $('#kind').textContent = entry.group ? '群聊' : '联系人';
      $('#detail').scrollTop = 0;
    }
    function enter(entry) {
      // A virtual list may have recycled this DOM node since the last render.
      if (!entry?.row.isConnected || !panel?.contains(entry.row) || !same(entry, describe(entry.row))) {
        refresh();
        status('会话列表已更新，请重新选择');
        return;
      }
      leave();
      entry.row.click();
    }
    function appendSection(fragment, title, records, group) {
      if (!records.length) return;
      const button = document.createElement('button');
      button.className = 'section';
      button.dataset.section = title;
      button.setAttribute('aria-expanded', !collapsed.has(group));
      button.innerHTML = '<svg viewBox="0 0 24 24"><path d="m9 5 7 7-7 7"/></svg>';
      const count = document.createElement('span');
      count.className = 'count';
      count.textContent = records.length;
      button.append(title, count);
      button.onclick = () => {
        if (collapsed.has(group)) collapsed.delete(group);
        else collapsed.add(group);
        render();
      };
      fragment.append(button);
      if (collapsed.has(group)) return;
      let previous;
      for (const entry of records) {
        if (!group && previous !== entry.first) {
          previous = entry.first;
          const letter = document.createElement('div');
          letter.className = 'letter';
          letter.textContent = previous;
          fragment.append(letter);
        }
        const item = document.createElement('button');
        item.className = 'contact';
        item.title = entry.name;
        item.setAttribute('aria-pressed', 'false');
        const name = document.createElement('span');
        name.dir = 'auto';
        name.className = 'name';
        name.textContent = entry.name;
        item.append(portrait(entry, 38), name);
        item.onclick = () => { status(''); show(entry); };
        item.ondblclick = () => enter(entry);
        item.onkeydown = e => {
          if (e.key === 'Enter' && !e.isComposing) {
            e.preventDefault();
            enter(entry);
          }
        };
        items.set(entry, item);
        fragment.append(item);
      }
    }
    function render() {
      const focus = root.activeElement;
      const focusedEntry = [...items].find(([, button]) => button === focus)?.[0];
      const query = normalize(input.value);
      const visible = entries.filter(e => normalize(e.name).includes(query));
      const groups = visible.filter(e => e.group);
      const people = visible.filter(e => !e.group);
      const fragment = document.createDocumentFragment();
      items.clear();
      appendSection(fragment, '群聊', groups, true);
      appendSection(fragment, '联系人', people, false);
      if (!visible.length) {
        const note = document.createElement('p');
        note.textContent = query ? '未找到联系人或群聊' : '当前会话列表为空';
        fragment.append(note);
      }
      directory.replaceChildren(fragment);
      const available = [...items.keys()];
      show(available.find(e => same(e, selected))
        || available.find(e => e.row.classList.contains('conversationConversationItemcurConversation'))
        || available[0]);
      if (focusedEntry) {
        const next = items.get(available.find(e => same(e, focusedEntry))) || activeButton || input;
        next.focus({ preventScroll: true });
      } else if (focus?.dataset.section) {
        [...directory.querySelectorAll('.section')].find(b => b.dataset.section === focus.dataset.section)
          ?.focus({ preventScroll: true });
      }
    }
    function refresh() {
      if (!panel?.isConnected) return;
      entries = [...panel.querySelectorAll(rowSelector)].map(describe).filter(Boolean);
      entries.sort((a, b) => {
        if (a.group !== b.group) return a.group ? -1 : 1;
        if (!a.group && a.first !== b.first) {
          if (a.first === '#') return 1;
          if (b.first === '#') return -1;
          return a.first.localeCompare(b.first, 'en');
        }
        return collator.compare(a.name, b.name);
      });
      const groups = entries.filter(e => e.group).length;
      $('#summary').textContent = '当前会话 · ' + (entries.length - groups) + ' 位联系人 · ' + groups + ' 个群聊';
      render();
    }
    function schedule() {
      if (!pending) pending = requestAnimationFrame(() => { pending = 0; refresh(); });
    }
    function avatarLoaded(e) {
      if (e.target.matches?.('img.commonConversationIconnoDrag, .commonIMAvataravatarContainer img')
          && e.target.closest(rowSelector)) schedule();
    }
    const rowsObserver = new MutationObserver(records => {
      const relevant = rowSelector + ', ' + titleSelector + ', .commonIMAvataravatarContainer, .commonConversationIconnoDrag';
      if (records.some(record => {
        const node = record.target.nodeType === 3 ? record.target.parentElement : record.target;
        if (node?.closest(titleSelector + ', .commonIMAvataravatarContainer')) return true;
        return [...record.addedNodes, ...record.removedNodes].some(n =>
          n.matches?.(relevant) || n.querySelector?.(relevant));
      })) schedule();
    });
    function bindPanel() {
      const next = document.querySelector(panelSelector);
      if (next === panel && next) return;
      panel?.removeEventListener('load', avatarLoaded, true);
      rowsObserver.disconnect();
      panel = next;
      if (panel) {
        rowsObserver.observe(panel, { childList: true, subtree: true, characterData: true });
        panel.addEventListener('load', avatarLoaded, true);
        refresh();
      } else {
        entries = [];
        $('#summary').textContent = '当前会话';
        render();
      }
    }
    function theme() {
      dialog.classList.toggle('light', !!document.getElementById('duoshan-local-skin'));
    }
    $('#back').onclick = leave;
    $('#picker').onclick = () => {
      const picker = panel?.querySelector('.GroupMangerCreateGroupcreate');
      if (!picker?.isConnected) return status('抖音暂未提供好友选择入口');
      leave();
      picker.click();
    };
    $('#message').onclick = () => { if (selected) enter(selected); };
    $('#find').onclick = () => {
      const search = panel?.querySelector('.LeftPanelHeaderheader input:not(:disabled)');
      const picker = panel?.querySelector('.GroupMangerCreateGroupcreate');
      if (search?.isConnected) {
        leave();
        search.focus();
        search.click();
      } else if (picker?.isConnected) {
        leave();
        picker.click();
      } else status('请先返回聊天，等待抖音会话加载');
    };
    input.oninput = () => {
      status('');
      collapsed.clear();
      directory.scrollTop = 0;
      render();
    };
    dialog.oncancel = e => { e.preventDefault(); leave(); };
    root.addEventListener('keydown', e => {
      e.stopPropagation();
      if (e.defaultPrevented || e.isComposing || e.keyCode === 229) return;
      if (e.key === 'Escape') {
        e.preventDefault();
        if (input.value) { input.value = ''; input.oninput(); input.focus(); }
        else leave();
      } else if (e.key === 'Enter' && e.target === input && selected) {
        e.preventDefault();
        enter(selected);
      } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        const available = [...items.keys()];
        if (!available.length) return;
        const index = available.indexOf(selected) + (e.key === 'ArrowDown' ? 1 : -1);
        show(available[Math.max(0, Math.min(available.length - 1, index))]);
        activeButton.scrollIntoView({ block: 'nearest' });
        if (e.target !== input) activeButton.focus({ preventScroll: true });
      }
    });
    for (const name of ['keyup', 'keypress', 'click', 'dblclick', 'input', 'pointerdown']) {
      root.addEventListener(name, e => e.stopPropagation());
    }
    document.body.append(host);
    const themeObserver = new MutationObserver(theme);
    themeObserver.observe(document.head, { childList: true });
    // The official app may mount or replace the left panel after login.
    const retry = setInterval(() => {
      if (!panel?.isConnected && (panel || document.querySelector(panelSelector))) bindPanel();
    }, 800);
    teardown = () => {
      clearInterval(retry);
      cancelAnimationFrame(pending);
      rowsObserver.disconnect();
      themeObserver.disconnect();
      panel?.removeEventListener('load', avatarLoaded, true);
      dialog.close();
      host.remove();
    };
    theme();
    bindPanel();
    dialog.showModal();
  }
  return { open, close, isOpen };
}
