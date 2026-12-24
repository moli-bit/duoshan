(() => {
  if (location.origin !== 'https://www.douyin.com' || location.pathname !== '/chat' || window.duoshanChat) return;
  const contacts = (/*CONTACTS*/)(() => {});
  const tools = (/*TOOLS*/)();
  let paint;
  // A completed navigation can still have only a dark skeleton. Wait for
  // the actual target and a paint with the current skin before revealing it.
  function painted(target) {
    if (!target || (window.duoshanLight && !document.getElementById('duoshan-local-skin')?.sheet)) {
      paint = null;
      return false;
    }
    if (paint?.target !== target) {
      const next = paint = {target, start:performance.now(), done:false};
      requestAnimationFrame(() => requestAnimationFrame(() => { next.done = true; }));
    }
    // Minimized/occluded WebView2 windows can suspend animation frames.
    const elapsed = performance.now() - paint.start;
    return elapsed >= 200 && (paint.done || elapsed >= 900);
  }
  window.duoshanChat = {
    resetPaint() { paint = null; },
    state() {
      const im = document.querySelector('.imContainer');
      if (!im) {
        const login = document.querySelector('.douyin_login_new_class,[data-e2e="login-modal"]');
        return painted(login) ? 'guest' : '';
      }
      const list = im?.querySelector('.conversationConversationListwrapper,.LeftPanelEmptywrapper');
      if (!list || !im.querySelector('.LeftPanelHeaderheader') ||
          im.querySelector('.commonPageLoadingleftPanelFull,.commonPageLoadingleftPanel')) {
        paint = null;
        return '';
      }
      if (!painted(list)) return '';
      return contacts.isOpen() ? 'contacts' : 'chat';
    },
    open() { tools.close(); contacts.open(); },
    close() { contacts.close(); }
  };
})();
