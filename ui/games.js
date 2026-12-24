name => {
  if (location.origin !== 'https://www.douyin.com' || location.pathname !== '/microgame') return;
  if (!name) return;
  // Focus the requested listing only. The player decides whether to start,
  // log in, accept permissions or launch the PC client on the official page.
  let tries=0;
  const timer=setInterval(()=>{
    const cards=document.querySelectorAll('.micro-game-center .micro-game-card');
    const card=Array.from(cards).find(c=>c.querySelector('.micro-game-card-info-name')?.textContent?.trim()===name);
    if(card){
      clearInterval(timer);
      card.style.outline='3px solid #11c887';
      card.style.outlineOffset='2px';
      card.style.borderRadius='10px';
      card.scrollIntoView({block:'center',inline:'center'});
    }else if(++tries>=24){
      clearInterval(timer);
      const note=document.createElement('div');
      note.textContent='推荐列表已更新，请在抖音中搜索「'+name+'」';
      Object.assign(note.style,{position:'fixed',bottom:'26px',left:'50%',transform:'translateX(-50%)',background:'#161722',color:'white',padding:'12px 18px',borderRadius:'10px',zIndex:'99999',pointerEvents:'none'});
      document.body.append(note);setTimeout(()=>note.remove(),6000);
    }
  },250);
}
