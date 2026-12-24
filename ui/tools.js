() => {
  const get = (selector, base = document) => base?.querySelector(selector);
  const selected = () => get('.componentsLeftPanelwrapper .conversationConversationItemcurConversation');
  const header = () => get('.imContainer .RightPanelHeaderconvHeader');
  const name = () => get('.RightPanelHeadertitle', header())?.textContent.trim() || '';
  const host = document.createElement('div');
  host.id = 'duoshan-tools';
  const root = host.attachShadow({ mode:'open' });
  root.innerHTML = `
    <style>/*TOOLS_CSS*/</style>
    <div class="buttons">
      <button id="phone" title="语音通话" aria-label="语音通话" aria-expanded="false">
        <svg viewBox="0 0 24 24"><path d="M4.7 2.6 8.4 7a1.2 1.2 0 0 1 0 1.6l-1.5 1.6c1.2 2.6 3.1 4.5 5.8 5.8l1.7-1.6c.4-.4 1.1-.4 1.5 0l4.3 3.8c.6.5.6 1.2.1 1.8l-1.6 1.5c-2.5 2.2-9.4-1.5-13.1-5.6S-.1 6.6 1.9 4l1.2-1.4c.4-.4 1.2-.4 1.6 0Z"/><rect x="12" y="3.2" width="6.8" height="5.9" rx="1"/><path d="m19 5 3-1.4v5L19 7"/></svg>
      </button>
      <button id="more" title="聊天信息" aria-label="聊天信息" aria-expanded="false">
        <svg viewBox="0 0 24 24" fill="currentColor" stroke="none"><circle cx="5" cy="12" r="1.6"/><circle cx="12" cy="12" r="1.6"/><circle cx="19" cy="12" r="1.6"/></svg>
      </button>
    </div>
    <div id="panel" hidden role="dialog" aria-label="聊天工具">
      <section id="info">
        <div class="people">
          <button id="person"><canvas width="80" height="80"></canvas><span></span></button>
          <button id="add" title="选择好友发起群聊"><b>＋</b><span>添加</span></button>
        </div>
        <button id="search" class="row divider">查找聊天内容<i></i></button>
        <button id="mute" class="row" role="switch">消息免打扰<em></em></button>
        <button id="pin" class="row" role="switch">置顶聊天<em></em></button>
        <button id="clear" class="row danger">清空聊天记录</button>
        <button id="original" class="row">抖音聊天设置<i></i></button>
      </section>
      <section id="call" hidden>
        <strong>语音通话</strong>
        <p>抖音网页版暂不支持语音和视频通话。请在手机抖音的「消息」中打开该会话，选择通话。</p>
      </section>
      <section id="find" hidden>
        <button id="back">‹　查找聊天内容</button>
        <input type="search" placeholder="搜索当前会话" aria-label="查找聊天内容">
        <div class="match"><span id="count"></span><button id="prev" title="上一条">↑</button><button id="next" title="下一条">↓</button></div>
        <p>仅查找已加载的文字消息。向上翻阅后可以查找更早的内容。</p>
      </section>
      <section id="confirm" hidden>
        <strong>清空聊天记录？</strong>
        <p>确认要清空与「<span id="target"></span>」的聊天记录吗？此操作可能无法撤销。</p>
        <div class="confirm"><button id="cancel">取消</button><button id="proceed" class="danger">确认清空</button></div>
      </section>
      <p id="status" role="status" hidden></p>
    </div>`;
  const $ = id => root.getElementById(id);
  const panel = $('panel');
  const input = get('input',root);
  const style = document.createElement('style');
  style.textContent = `
    .RightPanelHeaderconvHeader:has(> #duoshan-tools) .RightPanelHeadertitleBarMoreIcon { display:none!important }
    .RightPanelHeaderconvHeader:has(> #duoshan-tools) .RightPanelHeadertitleBarContainer { margin-right:0 }
    ::highlight(ds-chat-result) {background:#ffe07a;color:#14171b}
  `;
  document.head.append(style);
  let context, found = [], index = -1, busy = false, searchTimer;
  const track = new MutationObserver(() => {
    if (context && !current(context)) return close();
    if (context && !$('find').hidden && input.value) {
      clearTimeout(searchTimer);
      searchTimer = setTimeout(() => find(0, true), 160);
    }
  });
  function resetFind() {
    clearTimeout(searchTimer);
    CSS.highlights?.delete('ds-chat-result');
    found = [];
    index = -1;
    input.value = '';
  }
  function close() {
    track.disconnect();
    panel.hidden = true;
    context = null;
    resetFind();
    $('phone').setAttribute('aria-expanded','false');
    $('more').setAttribute('aria-expanded','false');
  }
  function current(c) {
    return !!c && context === c && c.header === header() && c.row === selected() && c.name === name()
      && c.label === get('.conversationConversationItemtitle', c.row)?.textContent.trim();
  }
  function note(text) {
    $('status').textContent = text;
    $('status').hidden = !text;
  }
  function display(section) {
    for (const node of root.querySelectorAll('section')) node.hidden = node.id !== section;
    note('');
    panel.hidden = false;
    $('phone').setAttribute('aria-expanded',section === 'call');
    $('more').setAttribute('aria-expanded',section !== 'call');
    placePanel();
  }
  function placePanel() {
    if (panel.hidden) return;
    const box = host.getBoundingClientRect();
    panel.style.top = Math.max(0,box.bottom - 1) + 'px';
    panel.style.maxHeight = Math.max(90,innerHeight - box.bottom - 8) + 'px';
  }
  function sync() {
    if (!current(context)) return close();
    const row = context.row;
    const set = (id, active) => {
      $(id).setAttribute('aria-checked',String(!!active));
      $(id).disabled = busy;
    };
    set('pin', row?.classList.contains('conversationConversationItemisStickOnTop'));
    set('mute', get('.ConversationItemTagNextToTitlemuteIcon',row));
  }
  function showInfo() {
    if (!current(context)) return close();
    const person = $('person');
    const title = context.name || '当前会话';
    get('span',person).textContent = title;
    person.title = title;
    const avatar = get('.RightPanelHeaderuser img',context.header) ||
      get('.commonIMAvataravatarContainer img,img.commonConversationIconnoDrag',context.row);
    const ctx = get('canvas',person).getContext('2d');
    ctx.clearRect(0,0,80,80);
    if (avatar?.naturalWidth) ctx.drawImage(avatar,0,0,80,80);
    else { ctx.fillStyle = '#18895d'; ctx.font = '36px sans-serif'; ctx.textAlign = 'center'; ctx.fillText([...title][0],40,53); }
    resetFind();
    sync();
    display('info');
  }
  function open(call) {
    if (!panel.hidden && ($('call').hidden !== call)) return close();
    close();
    const row = selected();
    context = {row,header:header(),name:name(),label:get('.conversationConversationItemtitle',row)?.textContent.trim()};
    if (row) track.observe(row,{attributes:true,attributeFilter:['class'],childList:true,subtree:true,characterData:true});
    track.observe(context.header.closest('.componentsRightPanelwrapper') || context.header,
      {subtree:true,childList:true,characterData:true});
    if (call) display('call'); else showInfo();
  }
  $('more').onclick = () => open(false);
  $('phone').onclick = () => open(true);
  $('person').onclick = () => {
    if (!current(context)) return close();
    const button = get('.RightPanelHeaderuser',context.header);
    if (!button) return note('当前会话没有可用的资料页。');
    close();button.click();
  };
  const trigger = el => {
    if (el.click) el.click();
    else el.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,view:window}));
  };
  const settingsTab = () => [...document.querySelectorAll('.componentsRightPanelgroupTabs .semi-tabs-tab')]
    .find(el => el.textContent.trim() === '设置');
  function officialSettings() {
    const tab = settingsTab();
    if (tab) {
      if (!tab.classList.contains('semi-tabs-tab-active')) trigger(tab);
      return true;
    }
    if (get('.conversationConversationInfoopen')) return true;
    const more = get('.RightPanelHeadertitleBarMoreIcon',header());
    if (!more) return false;
    trigger(more);
    return true;
  }
  $('original').onclick = () => {
    if (!current(context)) return close();
    if (officialSettings()) close(); else note('当前会话未提供其他设置。');
  };
  $('add').onclick = () => {
    if (!current(context)) return close();
    const invite = [...document.querySelectorAll('.GroupParticipantsoverviewactionItem')]
      .find(el => /^(添加|邀请)(成员|群成员|好友)?$/.test(el.textContent.trim()));
    if (!invite && settingsTab()) {
      officialSettings();close();return;
    }
    const picker = invite || get('.LeftPanelHeaderheader .GroupMangerCreateGroupcreate');
    if (!picker) return note('请在手机抖音中添加成员。');
    close();trigger(picker);
  };
  // Use only official controls in the active conversation. Never infer a
  // destructive action from a menu position, an icon or a partial label.
  const labels = {
    mute: /^(消息免打扰|消息勿扰|免打扰|开启消息免打扰|关闭消息免打扰|取消消息免打扰)$/,
    pin: /^(置顶聊天|置顶会话|置顶|取消置顶|取消置顶聊天|取消置顶会话)$/,
    clear: /^(清空聊天记录|清除聊天记录)$/
  };
  function control(kind,c) {
    const scope = c.header.closest('.imContainer');
    if (!scope || scope.querySelectorAll('.RightPanelHeaderconvHeader').length !== 1) return;
    const rows = scope.querySelectorAll(
      ':is(.conversationConversationInfoopen,.RightPanelSettingssettingsTabPage) .ConversationInfoConversationInfoItemitemContainer');
    const matches = [];
    for (const row of rows) {
      const title = get('.ConversationInfoConversationInfoItemleftArea', row)?.textContent.trim();
      if (!row.getClientRects().length || !title || !labels[kind].test(title)) continue;
      if (kind === 'clear') {matches.push(row);continue;}
      const toggle = get('input[type="checkbox"],[role="switch"],.semi-switch', row);
      if (toggle && !toggle.disabled && !get('.semi-switch-disabled',row)) matches.push(toggle);
    }
    if (matches.length === 1) return matches[0];
  }
  const wait = ms => new Promise(resolve => setTimeout(resolve,ms));
  async function operate(kind) {
    const c = context;
    if (busy || !current(c)) return;
    if (!c.label || !c.name || !c.row?.isConnected ||
        (c.label !== c.name && !c.name.startsWith(c.label+'(') && !c.name.startsWith(c.label+'（'))) {
      showInfo();
      note('无法确认当前会话，请从抖音聊天设置中操作。');
      return;
    }
    busy = true;
    sync();
    note('正在读取抖音会话设置…');
    try {
      let button = control(kind,c);
      if (!button && officialSettings()) {
        for (let i = 0; i < 12 && !button; i++) {
          await wait(80);
          if (!current(c)) return;
          button = control(kind,c);
        }
      }
      // Some conversations expose pin/mute only in the row's context menu.
      if (!button && c.row && kind !== 'clear' && current(c) && !get('.ConversationItemMenuwrapper')) {
        const rect = c.row.getBoundingClientRect();
        c.row.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,view:window,
          button:2,clientX:rect.left+40,clientY:rect.top+20}));
        await wait(170);
        if (!current(c)) return;
        const actions = [...document.querySelectorAll('.ConversationItemMenuwrapper .ConversationItemMenumenuItem')]
          .filter(el => el.getClientRects().length && labels[kind].test(el.textContent.trim()));
        if (actions.length === 1) button = actions[0];
      }
      if (!current(c)) return;
      if (!button?.isConnected) {
        showInfo();
        note('抖音没有提供此操作，请在手机抖音中处理。');
        return;
      }
      close();
      trigger(button);
    } finally {
      busy = false;
      if (context) sync();
    }
  }
  $('pin').onclick = () => operate('pin');
  $('mute').onclick = () => operate('mute');
  $('clear').onclick = () => {
    if (!current(context) || busy) return;
    $('target').textContent = context.name || '当前会话';
    display('confirm');$('cancel').focus();
  };
  $('cancel').onclick = () => busy ? close() : showInfo();
  $('proceed').onclick = () => operate('clear');
  // Find is confined to currently rendered text bubbles, in this document.
  // No message strings are returned to Rust, stored or sent elsewhere.
  function find(step = 0, refresh = false) {
    if (!current(context)) return close();
    const key = input.value.trim().toLowerCase();
    CSS.highlights?.delete('ds-chat-result');
    if (!step || found.some(n => !n.isConnected)) {
      const previous = found[index];
      const pane = context.header.closest('.componentsRightPanelwrapper');
      found = key && pane ? [...pane.querySelectorAll('.MessageItemTextbubbleContent')]
        .filter(n => n.getClientRects().length && n.textContent.toLowerCase().includes(key)) : [];
      index = refresh && found.includes(previous) ? found.indexOf(previous) : found.length - 1;
    } else if (found.length) index = (index + step + found.length) % found.length;
    $('count').textContent = !key ? '输入关键词' : found.length ? (index+1) + ' / ' + found.length : '未找到相关消息';
    $('prev').disabled = $('next').disabled = !found.length;
    if (!found.length) return;
    const match = found[index];
    const range = document.createRange();
    range.selectNodeContents(match);
    if (CSS.highlights) CSS.highlights.set('ds-chat-result',new Highlight(range));
    if (!refresh) match.scrollIntoView({block:'center',behavior:'instant'});
  }
  $('search').onclick = () => {display('find');input.focus();find();};
  input.oninput = () => find();
  input.onkeydown = e => {
    if (e.key === 'Enter' && !e.isComposing) { e.preventDefault();find(e.shiftKey ? 1 : -1); }
  };
  $('prev').onclick = () => find(-1);
  $('next').onclick = () => find(1);
  $('back').onclick = showInfo;
  root.addEventListener('keydown', e => {
    e.stopPropagation();
    if (e.key === 'Escape') {close();$('more').focus();}
  });
  for (const event of ['click','pointerdown','mousedown','keypress','keyup','input'])
    root.addEventListener(event,e => e.stopPropagation());
  document.addEventListener('pointerdown',e => {
    if (!panel.hidden && !e.composedPath().includes(host)) close();
  },true);
  document.addEventListener('keydown',e => { if (e.key === 'Escape') close(); });
  window.addEventListener('resize',placePanel);
  function update() {
    const h = header();
    if (context) sync();
    if (h && host.parentElement !== h) h.append(host);
    else if (!h && host.isConnected) host.remove();
    host.classList.toggle('light',!!document.getElementById('duoshan-local-skin'));
  }
  const observer = new MutationObserver(update);
  observer.observe(document.body,{subtree:true,childList:true});
  observer.observe(document.head,{childList:true});
  update();
  return { close };
}
