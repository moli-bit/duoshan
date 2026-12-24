css => {
  if (location.origin !== 'https://www.douyin.com' || location.pathname !== '/chat') return;
  const id = 'duoshan-local-skin';
  window.duoshanLight = !!css;
  window.duoshanChat?.resetPaint();
  document.getElementById(id)?.remove();
  if (!css) return;
  const style = document.createElement('style');
  style.id = id;
  style.textContent = css;
  document.head.append(style);
}
