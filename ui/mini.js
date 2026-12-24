'use strict';
const $ = id => document.getElementById(id);
const send = msg => window.ipc.postMessage(msg);
const hub = document.documentElement.dataset.mode === 'hub';
const center = {kind:'center',title:'抖音小游戏'};
const games = [
  {title:'掌上谈兵',art:'tiles',category:'策略对抗'},
  {title:'镇邪人',art:'fantasy',category:'角色扮演'},
  {title:'梦幻消除战',art:'kittens',category:'休闲消除'},
  {title:'时尚百货城',art:'house',category:'模拟经营'}
].map(g=>({...g,kind:'game'}));
let current, timer, mode = '', action = '', expanded = '', editMode=false;
function notify(text) {
  clearTimeout(timer);
  $('notice').hidden = false;
  $('notice').textContent = text;
  timer = setTimeout(()=>$('notice').hidden=true,3200);
}
function tools(next) {
  if(next===mode)next='';
  mode=next;
  document.body.classList.toggle('menu',mode==='menu');
  $('tools').hidden=mode!=='menu';
  $('qr').hidden=mode!=='scan';
  if(!hub) send(mode || 'collapse');
}
function read(key){
  try {const list=JSON.parse(localStorage.getItem(key));return Array.isArray(list)?list:[]}
  catch {return []}
}
function write(key,list){
  try {localStorage.setItem(key,JSON.stringify(list));return true}
  catch {notify('本机存储不可用，无法保存');return false}
}
const idOf=i=>i.kind+'|'+(i.kind==='link'?i.url:i.title);
const without=(key,i)=>read(key).filter(t=>idOf(t)!==idOf(i));
const pinned=i=>read('saved').some(t=>idOf(t)===idOf(i));
function favorite(item,force){
  const was=pinned(item);
  const items=without('saved',item);
  if(force || !was)items.unshift(item);
  if(write('saved',items)) notify(force || !was?'已添加到我的常用':'已移出我的常用');
  render();
}
function openItem(i){send('open:'+JSON.stringify(i))}
function addLink(text=''){
  tools('');
  $('hint').textContent='';
  $('name').value='';
  $('share').value=text;
  $('form').showModal();
  (text?$('name'):$('share')).focus();
}
const el=(tag,cls,text='')=>{
  const n=document.createElement(tag);n.className=cls;n.textContent=text;return n;
};
function picture(i){
  const box=el('div','avatar');
  if(games.some(g=>g.art===i.art)){
    const ns='http://www.w3.org/2000/svg';
    const svg=document.createElementNS(ns,'svg'), use=document.createElementNS(ns,'use');
    svg.setAttribute('viewBox','0 0 180 240');svg.setAttribute('preserveAspectRatio','xMidYMid slice');
    use.setAttribute('href','#cover-'+i.art);svg.append(use);box.append(svg);
  }else{
    const hue=Array.from(i.title).reduce((sum,c)=>sum+c.codePointAt(0),188)%360;
    box.style.background='linear-gradient(145deg,hsl('+hue+' 67% 63%),hsl('+(hue+27)+' 58% 42%))';
    box.textContent=Array.from(i.title)[0];
  }
  return box;
}
function tile(i,game=false) {
  const box=el('div',game?'game':'tile');
  const start=el('button','start');
  start.title='打开'+i.title;
  const pic=picture(i);
  if(game)pic.className='art';
  start.append(pic,el(game?'b':'span','',i.title));
  if(game)start.append(el('small','',i.category));
  start.onclick=()=>openItem(i);
  const saved=pinned(i);
  const mark=el('button','mark'+(saved?' on':''),saved?'★':'☆');
  mark.title=saved?'移出常用':'加入常用';
  mark.setAttribute('aria-label',mark.title+' '+i.title);
  mark.onclick=()=>favorite(i);
  box.append(start,mark);
  return box;
}
function row(key,items,emptyText) {
  const line=$(key);
  line.replaceChildren();
  if(!items.length && emptyText) {
    const add=el('button','empty');
    add.append(el('span','plus','+'),el('span','',emptyText));
    add.onclick=()=>addLink();
    line.append(add);
  }else{
    const count=expanded===key || key==='matches'?items.length:Math.max(4, Math.min(7,Math.floor((line.clientWidth+6)/(innerWidth<=520?67:76))));
    line.append(...items.slice(0,count).map(i=>tile(i)));
  }
}
function render() {
  if(!hub){
    if(current)$('star').textContent=pinned(current)?'移出常用':'加入常用';
    return;
  }
  const saved=read('saved'),recent=read('recent');
  const text=$('query').value.trim();
  const searching=!!text;
  $('results').hidden=!searching;
  $('recentBox').hidden=$('savedBox').hidden=$('gameBox').hidden=searching;
  $('saved').classList.toggle('managing',editMode);
  if(searching){
    const all=new Map();
    for(const i of [...saved,...recent,...games,center]) if(i.title.toLowerCase().includes(text.toLowerCase()))all.set(idOf(i),i);
    row('matches',[...all.values()]);
    $('matches').hidden=!all.size;
    $('online').textContent=/https?:\/\//i.test(text)?'打开或收藏分享链接':'在抖音搜索「'+text+'」';
    return;
  }
  row('recent',recent,'还没有最近使用的小程序，粘贴链接试试');
  row('saved',saved,'添加常用小程序');
  $('history').textContent=expanded==='recent'?'收起':'更多';
  $('allSaved').textContent=editMode?'完成':'我的小程序';
  $('games').replaceChildren(...games.map(i=>tile(i,true)));
}
function drawQr(matrix) {
  const canvas=$('qr').querySelector('canvas'), scale=6;
  canvas.width=canvas.height=(matrix.length+8)*scale;
  const ctx=canvas.getContext('2d');
  ctx.fillStyle='#fff';ctx.fillRect(0,0,canvas.width,canvas.height);
  ctx.fillStyle='#101013';
  matrix.forEach((row,y)=>Array.from(row).forEach((bit,x)=>{
    if(bit==='1')ctx.fillRect((x+4)*scale,(y+4)*scale,scale,scale);
  }));
}
window.receive=({event,value})=>{
  if(event==='ready'){
    document.documentElement.dataset.theme=value.light?'light':'dark';
    current=value.item;
    if(current){$('title').textContent=current.title;$('title').title=current.title;}
    render();
  }else if(event==='theme')document.documentElement.dataset.theme=value?'light':'dark';
  else if(event==='error'){
    if($('form').open)$('hint').textContent=value;else notify(value);
  }else if(event==='link'){
    const title=$('name').value.trim() || '小程序 '+new URL(value).hostname.split('.')[0].toUpperCase()+' · '+(new URL(value).pathname.split('/').filter(Boolean).at(-1)||'分享').slice(0,7);
    const item={kind:'link',url:value,title};
    $('form').close();$('query').value='';
    if(action==='open')openItem(item);else favorite(item,true);
    render();
  }else if(event==='opened'){
    write('recent',[value,...without('recent',value)].slice(0,60));render();
  }else if(event==='qr')drawQr(value);
};
$('min').onclick=()=>send('min');$('close').onclick=()=>send('close');
$('maximize').onclick=()=>{tools('');send('max')};
$('more').onclick=()=>tools('menu');
$('star').onclick=()=>{if(current)favorite(current);tools('')};
$('scan').onclick=()=>tools('scan');$('hideQR').onclick=()=>tools('');
for(const b of document.querySelectorAll('[data-act]'))b.onclick=()=>{tools('');send(b.dataset.act)};
$('add').onclick=()=>addLink();
$('cancel').onclick=()=>$('form').close();
$('addForm').onsubmit=event=>{
  event.preventDefault();
  $('hint').textContent='';
  action=event.submitter?.value||'keep';
  send('link:'+$('share').value.replace(/[\n\r\t]/g,' ').trim());
};
$('history').onclick=()=>{
  if(!read('recent').length){notify('打开过的小程序会显示在这里');return}
  expanded=expanded==='recent'?'':'recent';editMode=false;render();
};
$('allSaved').onclick=$('manage').onclick=()=>{
  tools('');
  if(!read('saved').length){addLink();return}
  editMode=!editMode;expanded=editMode?'saved':'';render();
};
$('clear').onclick=()=>{tools('');$('confirmClear').showModal()};
$('keepHistory').onclick=()=>$('confirmClear').close();
$('removeHistory').onclick=()=>{write('recent',[]);$('confirmClear').close();render()};
$('play').onclick=$('center').onclick=()=>openItem(center);
$('query').oninput=render;
$('reset').onclick=()=>{$('query').value='';render()};
$('online').onclick=()=>{
  const text=$('query').value.trim();
  if(!text)return;
  if(/https?:\/\//i.test(text)){addLink(text);return}
  const hit=[...read('saved'),...read('recent'),...games,center].find(i=>i.title===text);
  openItem(hit||{kind:'search',title:text});
};
$('query').onkeydown=e=>{if(e.key==='Enter'&&!e.isComposing)$('online').click()};
$('query').addEventListener('paste',e=>{
  const text=e.clipboardData.getData('text/plain');
  if(/https?:\/\//i.test(text)){e.preventDefault();addLink(text)}
});
document.addEventListener('keydown',e=>{
  if(e.key==='Escape'&&mode)tools('');
  if(e.ctrlKey&&e.key.toLowerCase()==='f'&&hub){e.preventDefault();$('query').focus()}
});
let last;
$('grip').onmousedown=e=>{
  if(e.button!==0)return;
  e.preventDefault();
  if(last&&e.timeStamp-last.timeStamp<430&&Math.hypot(e.screenX-last.screenX,e.screenY-last.screenY)<5){
    send('max');last=null;
  }else{last=e;send('drag')}
};
for(const d of ['n','s','e','w','nw','ne','sw','se']){
  const edge=el('div','edge '+d);
  edge.style.cursor=d+'-resize';
  edge.onmousedown=e=>{if(e.button===0){e.preventDefault();send('resize:'+d)}};
  document.body.append(edge);
}
window.addEventListener('storage',render);
window.addEventListener('pageshow',render);
if(hub)window.addEventListener('resize',render);
send('ready');
