(() => {
  // Only use the profile portrait on Douyin's own "me" page. Never fall
  // back to an arbitrary avatar (a search result, group or chat partner).
  if (location.origin !== 'https://www.douyin.com' || location.pathname !== '/user/self') return;
  let started = false;
  window.duoshanPortrait = () => {
    if (started || location.pathname !== '/user/self') return '';
    const img = document.querySelector('[data-e2e="user-detail"] [data-e2e="live-avatar"] img');
    if (!img?.naturalWidth || !document.querySelector('[data-e2e="user-info"]')) return '';
    const url = new URL(img.currentSrc);
    if (url.protocol !== 'https:' || !url.hostname.endsWith('.douyinpic.com')) return '';
    started = true;
    const source = new Image();
    source.crossOrigin = 'anonymous';
    source.referrerPolicy = 'no-referrer';
    source.onload = () => {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = 96;
      canvas.getContext('2d').drawImage(source, 0, 0, 96, 96);
      const png = canvas.toDataURL('image/png');
      window.duoshanPortrait = () => png;
    };
    source.src = url.href;
    return '';
  };
})();
