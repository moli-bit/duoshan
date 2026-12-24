"""Render local chat fixtures with Edge. No network or existing profiles needed."""
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
UI = ROOT / "ui"
EDGE = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft/Edge/Application/msedge.exe"


def read(name):
    return (UI / name).read_text(encoding="utf8")


def fixture():
    chat = (read("chat.js")
            .replace("location.origin !== 'https://www.douyin.com' || location.pathname !== '/chat' || ", "")
            .replace("/*CONTACTS*/", read("contacts.js"))
            .replace("/*TOOLS*/", read("tools.js"))
            .replace("/*TOOLS_CSS*/", read("tools.css")))
    return """<!doctype html><meta charset="utf-8"><style id="duoshan-local-skin">""" + read("chat.css") + """</style>
<style>
body{margin:0;background:#fafafa}.imContainer{display:grid;grid-template-columns:285px 1fr;height:100vh}
.componentsLeftPanelwrapper{padding:18px}.LeftPanelHeaderheader{padding:10px}.LeftPanelHeaderheader input{border:none;padding:6px;border-radius:5px}
.conversationConversationItemwrapper{display:flex;align-items:center;gap:10px;padding:10px}
.commonIMAvataravatarContainer,.commonConversationIconnoDrag{width:36px;height:36px;background:#8cc5b3}
.RightPanelHeaderconvHeader{height:60px;display:flex;align-items:center;justify-content:space-between;padding-left:15px;border-bottom:1px solid #eee}
.MessageItemTextbubbleContent{background:#eee;margin:25px;width:fit-content;padding:10px;border-radius:6px}
.componentsemojiim-saas-modal{margin:40px;width:250px}
.semi-modal-content{padding-top:18px;border-radius:12px;box-shadow:0 3px 16px #0001;overflow:hidden;font-size:28px;text-align:center}
.emojiEmojisModalTabtabs {display:flex;font-size:14px;margin-top:14px}
.emojiEmojisModalTabsubTab{padding:10px 22px}
.imDark .ContentBottomHasReadpopoverContent{border:1px solid rgba(255,255,255,.08);border-radius:9px;overflow:hidden}
.imDark .ContentBottomHasReadpopWrapper{background-color:rgb(50,52,66);padding:14px}
.imDark .ContentBottomHasReadpopWrapper .ContentBottomHasReadtopReadNumTip,
.imDark .ContentBottomHasReadpopUserWrapper .ContentBottomHasReadpopUserName{color:white}
.imDark .ContentBottomHasReadpopWrapper .ContentBottomHasReadscrollWrapper .ContentBottomHasReadpopBottomTip{color:rgba(255,255,255,.5)}
.ContentBottomHasReadscrollWrapper{overflow:auto;max-height:96px}
.ContentBottomHasReadpopUserWrapper{display:flex;align-items:center;gap:8px;padding:8px 0}
.ContentBottomHasReadpopUserAvatar{width:30px;height:30px;background:#8cc5b3;border-radius:5px}
</style>
<div class="imContainer componentsEntrywrapper">
<section class="componentsLeftPanelwrapper">
<div class="LeftPanelHeaderheader"><input placeholder="搜索"><button class="GroupMangerCreateGroupcreate">+</button></div>
<div class="conversationConversationListwrapper">
<div class="conversationConversationItemwrapper conversationConversationItemcurConversation">
<div class="commonIMAvataravatarContainer"></div><div class="conversationConversationItemtitle">小雨</div></div>
<div class="conversationConversationItemwrapper"><div class="commonConversationIconnoDrag"></div><div class="conversationConversationItemtitle">摄影同好会</div></div>
<div class="conversationConversationItemwrapper"><div class="commonIMAvataravatarContainer"></div><div class="conversationConversationItemtitle">小林</div></div>
</div></section>
<main class="componentsRightPanelwrapper">
<div class="RightPanelHeaderconvHeader"><div class="RightPanelHeaderuser"><span class="RightPanelHeadertitle">小雨</span></div>
<div class="RightPanelHeadertitleBarMoreIcon"></div></div>
<p class="MessageItemTextbubbleContent">明天去拍照吗？</p>
<div class="componentsemojiim-saas-modal"><div class="semi-modal-content">😃　🥳　🌟　🌈
<div class="emojiEmojisModalTabtabs emojiEmojisModalTabisDark"><span class="emojiEmojisModalTabsubTab emojiEmojisModalTabactiveDark">表情</span><span class="emojiEmojisModalTabsubTab">收藏</span><span class="emojiEmojisModalTabsubTab">GIF</span></div>
</div></div>
<div class="conversationConversationInfoopen"></div>
</main></div>
<div class="imDark" style="position:fixed;left:325px;bottom:30px;width:250px">
<div class="semi-popover-content ContentBottomHasReadpopoverContent">
<div class="ContentBottomHasReadpopWrapper">
<div class="ContentBottomHasReadtopReadNumTip">1 人已读</div>
<div class="ContentBottomHasReadscrollWrapper">
<div class="ContentBottomHasReadpopUserWrapper">
<span class="ContentBottomHasReadpopUserAvatar"></span><span class="ContentBottomHasReadpopUserName">小林</span>
</div><div class="ContentBottomHasReadpopBottomTip">已显示全部</div>
</div></div></div></div>
<script>""" + chat + """</script><script>""" + CHECKS + "</script>"


CHECKS = """
const $ = s => document.querySelector(s);
const tools = $('#duoshan-tools').shadowRoot;
const t = id => tools.getElementById(id);
const click = id => t(id).click();
const wait = ms => new Promise(resolve => setTimeout(resolve,ms));
const check = (result,key) => {if(!result) throw new Error(key)};
const more = () => { if(t('panel').hidden) click('more'); };
const dump = msg => { document.body.textContent = msg };
async function tests(){
  more();
  if (location.hash === '#view') {await wait(250);more();return;}
  const chat = window.duoshanChat;
  window.duoshanLight = true;
  check(chat.state() === '', 'initial paint must be covered');
  await wait(950);
  check(chat.state() === 'chat', 'reveal styled chat');
  const skeleton = document.createElement('div');
  skeleton.className = 'commonPageLoadingleftPanel';
  $('.imContainer').append(skeleton);
  check(chat.state() === '', 'loading skeleton must remain covered');
  skeleton.remove();
  check(chat.state() === '', 'wait for the replacement to paint');
  const bg = selector => getComputedStyle($(selector)).backgroundColor;
  check(bg('.semi-modal-content') === 'rgb(255, 255, 255)', 'emoji');
  check(bg('.emojiEmojisModalTabtabs') === 'rgb(244, 245, 246)', 'tabs');
  const readStyle = part => getComputedStyle($('.ContentBottomHasRead' + part));
  check(readStyle('popWrapper').backgroundColor === 'rgb(255, 255, 255)', 'read panel light');
  check(readStyle('popoverContent').borderTopColor === 'rgb(227, 228, 230)', 'read panel border');
  check(readStyle('scrollWrapper').scrollbarWidth === 'thin', 'read panel scrollbar');
  check(readStyle('topReadNumTip').color === 'rgb(25, 25, 25)', 'read panel heading');
  check(readStyle('popUserName').color === 'rgb(25, 25, 25)', 'read panel name');
  check(readStyle('popBottomTip').color === 'rgb(101, 105, 112)', 'read panel footer');
  check(t('person').title === '小雨','identity');
  click('search');
  const text = tools.querySelector('input');
  text.value = '拍照'; text.oninput();
  check(t('count').textContent === '1 / 1','query');
  const bubble = $('.MessageItemTextbubbleContent');
  bubble.after(bubble.cloneNode(true));
  await wait(300);
  check(t('count').textContent === '1 / 2','history');
  click('next');
  check(t('count').textContent === '2 / 2','next');
  click('back');click('phone');
  check(!t('call').hidden,'phone');
  click('more');click('clear');click('cancel');
  check(!t('info').hidden,'cancel');
  let actions=[];
  const settings=$('.conversationConversationInfoopen');
  function control(label,kind) {
    const row=document.createElement('div');
    row.className='ConversationInfoConversationInfoItemitemContainer';
    row.innerHTML='<span class="ConversationInfoConversationInfoItemleftArea">'+label+'</span>';
    const action=kind==='clear'?row:row.appendChild(document.createElement('input'));
    if (action!==row)action.type='checkbox';
    action.onclick=()=>actions.push(kind);
    settings.append(row);
  }
  control('置顶聊天','pin');control('消息免打扰','mute');
  click('pin');more();click('mute');more();
  check(actions.join(',')==='pin,mute','switches');
  click('clear');click('proceed');click('cancel');
  control('清空聊天记录','clear');
  await wait(250);
  check(actions.length===2,'cancel during pending');
  more();click('clear');click('proceed');
  check(actions.join(',')==='pin,mute,clear','confirm once');
  more();click('clear');
  $('.RightPanelHeadertitle').firstChild.nodeValue='其他会话';
  await wait(60);
  check(t('panel').hidden,'stale conversation');
  click('proceed');
  check(actions.length===3,'stale confirmation');
  window.duoshanChat.open();
  const contacts=$('#duoshan-local-contacts').shadowRoot;
  check(contacts.querySelector('dialog').open,'directory');
  const search=contacts.querySelector('input');
  search.value='小林';search.oninput();
  check(contacts.querySelector('h2').textContent==='小林','contact search');
  window.duoshanChat.close();
  check(!$('#duoshan-local-contacts'),'directory closed');
  $('#duoshan-local-skin').remove();
  check(readStyle('popWrapper').backgroundColor === 'rgb(50, 52, 66)', 'read panel dark');
  check(readStyle('topReadNumTip').color === 'rgb(255, 255, 255)', 'read panel dark heading');
  check(readStyle('popUserName').color === 'rgb(255, 255, 255)', 'read panel dark name');
  check(readStyle('popBottomTip').color === 'rgba(255, 255, 255, 0.5)', 'read panel dark footer');
  check(readStyle('scrollWrapper').scrollbarWidth === 'auto', 'read panel original scrollbar');
  check(chat.state() === '', 'missing light stylesheet must remain covered');
  window.duoshanLight = false;
  await wait(60);
  check(!$('#duoshan-tools').classList.contains('light'),'theme');
  dump('DUOSHAN_UI_OK');
}
tests().catch(e=>dump('FAILED '+e.message));
"""


if __name__ == "__main__":
    with TemporaryDirectory() as temp:
        page = Path(temp) / "chat.html"
        page.write_text(fixture(), encoding="utf8")
        args = [str(EDGE), "--headless=new", "--disable-extensions", "--disable-gpu",
                "--no-first-run", "--disable-background-networking", "--no-default-browser-check",
                "--user-data-dir=" + str(Path(temp) / "profile"), "--window-size=940,600",
                "--virtual-time-budget=4000"]
        if len(sys.argv) > 1:
            subprocess.run(args + ["--screenshot=" + str(Path(sys.argv[1]).resolve()),
                                    page.as_uri() + "#view"], check=True, timeout=30)
        else:
            result = subprocess.run(args + ["--dump-dom", page.as_uri()], capture_output=True,
                                    check=True, timeout=30)
            html = result.stdout.decode("utf8", errors="replace")
            assert "<body>DUOSHAN_UI_OK</body>" in html, html[-350:]
            print("UI smoke tests passed")
