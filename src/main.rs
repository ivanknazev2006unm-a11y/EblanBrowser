#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::{
    env, fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[cfg(target_os="windows")]
use std::process::Command;

use serde::{Deserialize, Serialize};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize as WindowLogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};
use wry::{dpi::{LogicalPosition, LogicalSize as WryLogicalSize}, Rect, WebViewBuilder};
use url::Url;

const HOME_PAGE: &str = r###"<!doctype html>
<html lang="ru" data-eblan-home="true">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="dark light">
<title>EblanBrowser — Новая вкладка</title>
<style>
:root{font-family:"Segoe UI",Arial,sans-serif;color-scheme:dark;--bg1:#090e1d;--bg2:#17213a;--text:#eef2ff;--muted:#9eacc9;--line:rgba(150,165,200,.22);--accent:#a78bfa;--accent2:#83e6cf;--field:#0b1325}
*{box-sizing:border-box}body{margin:0;min-height:100vh;overflow-x:hidden;color:var(--text);background:radial-gradient(ellipse at 18% 14%,color-mix(in srgb,var(--accent) 23%,transparent),transparent 36%),radial-gradient(ellipse at 85% 22%,color-mix(in srgb,var(--accent2) 12%,transparent),transparent 36%),linear-gradient(145deg,var(--bg1),var(--bg2) 55%,var(--bg1));transition:background .2s,color .2s}
body[data-theme="light"]{color-scheme:light;--bg1:#edf1fa;--bg2:#dce5f5;--text:#182238;--muted:#65718a;--line:rgba(52,67,98,.2);--field:#fff}
body[data-theme="forest"]{--bg1:#071b18;--bg2:#13382d;--muted:#a9cdbb;--field:#0b241e}
body[data-theme="ocean"]{--bg1:#071727;--bg2:#123b58;--muted:#a6c8df;--field:#081e32}
body[data-theme="rose"]{--bg1:#21101d;--bg2:#482139;--muted:#d5aabe;--field:#281322}
body[data-background="graphite"]{background:radial-gradient(ellipse at 50% 0%,#343b52 0,transparent 42%),linear-gradient(145deg,#090b12,#171b27 60%,#0b0e16)}
body[data-background="forest"]{background:radial-gradient(ellipse at 18% 18%,rgba(75,170,125,.28),transparent 38%),linear-gradient(145deg,#071b18,#153b2f 58%,#071612)}
body[data-background="ocean"]{background:radial-gradient(ellipse at 85% 12%,rgba(69,166,224,.28),transparent 38%),linear-gradient(145deg,#071727,#123b58 58%,#07131f)}
body[data-background="sunset"]{background:radial-gradient(ellipse at 75% 12%,rgba(248,140,130,.26),transparent 40%),linear-gradient(145deg,#1d1029,#562b50 58%,#151126)}
main{min-height:calc(100vh - 96px);display:flex;align-items:center;justify-content:center;padding:35px 22px 65px}.content{width:min(760px,100%);text-align:center;transform:translateY(-2vh)}.mark{width:76px;height:76px;margin:0 auto 20px;display:grid;place-items:center;border-radius:24px;color:#101629;font-size:43px;font-weight:900;background:linear-gradient(135deg,var(--accent),var(--accent2));box-shadow:0 12px 50px color-mix(in srgb,var(--accent) 32%,transparent)}h1{margin:0 0 8px;font-size:clamp(34px,5vw,48px);letter-spacing:-.9px}.subtitle{margin:0;color:var(--muted);font-size:15px}.search{display:flex;width:min(690px,100%);gap:10px;margin:32px auto 0;padding:8px;border:1px solid var(--line);border-radius:18px;background:var(--field);box-shadow:0 18px 55px rgba(0,0,0,.2)}.search input{flex:1;min-width:0;height:48px;padding:0 15px;border:0;outline:0;color:var(--text);background:transparent;font:16px "Segoe UI",Arial}.search input::placeholder{color:var(--muted)}.search button{border:0;border-radius:12px;padding:0 20px;color:#101629;background:linear-gradient(135deg,var(--accent2),var(--accent));font-weight:750;cursor:pointer}.channel{margin-top:22px}.channel a{display:inline-flex;align-items:center;gap:10px;min-height:44px;padding:0 18px;border:1px solid var(--line);border-radius:13px;color:var(--text);text-decoration:none;background:rgba(30,40,65,.55);transition:transform .15s,border-color .15s}.channel a:hover{transform:translateY(-2px);border-color:var(--accent)}.yt{display:grid;place-items:center;width:25px;height:18px;border-radius:6px;color:white;background:#e11d48;font-size:12px}.hint{margin-top:30px;color:var(--muted);font-size:12px;line-height:1.6}
</style>
</head>
<body data-theme="midnight">
<main><section class="content"><div class="mark">E</div><h1>EblanBrowser</h1><p class="subtitle">Твой интернет начинается здесь</p>
<form class="search" id="home-search"><input id="home-query" type="search" placeholder="Поиск в Яндексе или адрес сайта…" autocomplete="off" autofocus aria-label="Поиск или адрес"><button type="submit">Найти</button></form>
<div class="channel"><a href="https://www.youtube.com/@%D0%94%D0%BD%D0%B5%D0%B2%D0%BD%D0%B8%D0%BA%D0%A1%D0%B5%D1%80%D0%B5%D0%B3%D0%B8%D0%9F%D0%B8%D1%80%D0%B0%D1%82%D0%B0" target="_self"><span class="yt">▶</span> Канал «Дневник Серёги Пирата»</a></div>
<p class="hint">Ctrl + L — адресная строка · Ctrl + T — новая вкладка · Ctrl + D — закрепить текущий сайт<br>Закреплённые сайты находятся на панели под адресной строкой.</p></section></main>
<script>
(()=>{const form=document.getElementById('home-search'),input=document.getElementById('home-query');let engine='yandex';form.addEventListener('submit',e=>{e.preventDefault();const q=input.value.trim();if(!q)return;const looksLikeUrl=/^(https?:\/\/|localhost|127\.0\.0\.1|[\w.-]+\.[a-z]{2,})/i.test(q);const target=looksLikeUrl?(/^https?:\/\//i.test(q)?q:'https://'+q):({yandex:'https://yandex.ru/search/?text=',google:'https://www.google.com/search?q=',duckduckgo:'https://duckduckgo.com/?q='}[engine]||'https://yandex.ru/search/?text=')+encodeURIComponent(q);location.href=target;});window.__eblanHomeSetData=data=>{if(!data)return;if(data.settings){const s=data.settings;engine=s.search_engine||'yandex';document.body.dataset.theme=s.theme||'midnight';document.body.dataset.background=s.home_background||'aurora';document.documentElement.style.setProperty('--accent',s.accent_color||'#a78bfa');const image=(s.home_background_image||'').trim();if(/^https:\/\//i.test(image)){document.body.style.backgroundImage='linear-gradient(145deg,rgba(7,10,20,.78),rgba(7,10,20,.86)),url('+JSON.stringify(image)+')';document.body.style.backgroundSize='cover';document.body.style.backgroundPosition='center';document.body.style.backgroundAttachment='fixed';}else{document.body.style.removeProperty('background-image');document.body.style.removeProperty('background-size');document.body.style.removeProperty('background-position');document.body.style.removeProperty('background-attachment');}}};})();
</script>
</body></html>"###;

const BROWSER_TOOLBAR_TEMPLATE: &str = r###"
(() => {
  if (window.top !== window || window.__eblanBrowserToolbarInstalled) return;
  window.__eblanBrowserToolbarInstalled = true;
  const TAB_ID = __EBLAN_TAB_ID__;
  const IPC_TOKEN = "__EBLAN_IPC_TOKEN__";
  const COMPANION_DATA = "__EBLAN_COMPANION_DATA__";
  const install = () => {
    if (!document.documentElement || document.getElementById('__eblan_browser_chrome')) return;
    const host = document.createElement('div');
    host.id = '__eblan_browser_chrome';
    host.style.cssText = 'all:initial;position:fixed;inset:0;width:100%;height:100%;z-index:2147483647;display:block;pointer-events:none;';
    const shadow = host.attachShadow({mode:'open'});
    shadow.innerHTML = `
      <style>
        *{box-sizing:border-box}.chrome{width:100%;display:flex;flex-direction:column;position:relative;pointer-events:auto;color:var(--fg);font:14px/1.2 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
        button{display:inline-grid;place-items:center;border:1px solid var(--line);border-radius:10px;color:var(--fg);background:var(--btn);cursor:pointer;font:16px/1 "Segoe UI",Arial,sans-serif;transition:background .15s,transform .15s}button:hover{background:var(--btn-hover)}button:active{transform:scale(.96)}button:focus-visible,input:focus-visible,select:focus-visible{outline:2px solid var(--accent2);outline-offset:2px}
        .tabsbar{height:39px;flex:0 0 39px;display:flex;align-items:center;gap:6px;padding:4px 10px 0;background:var(--sub-bg);border-bottom:1px solid var(--line);overflow:hidden}.tabs-list{flex:1;min-width:0;height:100%;display:flex;align-items:flex-end;gap:5px;overflow-x:auto;scrollbar-width:thin}.tab{height:32px;min-width:100px;max-width:235px;flex:0 1 190px;display:flex;align-items:center;gap:6px;padding:0 8px;border:1px solid transparent;border-bottom:0;border-radius:10px 10px 0 0;background:transparent;color:var(--muted)}.tab.drag-target{border-color:var(--accent);background:var(--active)}.tab.active{height:34px;color:var(--fg);background:var(--bar-bg);border-color:var(--line);border-bottom:1px solid var(--bar-bg)}.tab-label{min-width:0;flex:1;display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;border:0;background:transparent;text-align:left;color:inherit;font:12px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}.tab-close{width:20px;height:20px;flex:0 0 20px;border:0;border-radius:6px;background:transparent;color:var(--muted);font-size:14px}.tab-close:hover{background:#704254;color:#fff}.tab-favicon{width:16px;height:16px;flex:0 0 16px;display:grid;place-items:center;font-size:12px}.tab-favicon img{width:16px;height:16px;object-fit:contain;border-radius:3px}.tab-spinner{width:13px;height:13px;border:2px solid var(--line);border-top-color:var(--accent2);border-radius:50%;animation:tab-spin .75s linear infinite}@keyframes tab-spin{to{transform:rotate(360deg)}}.tab-add{width:29px;height:29px;flex:0 0 29px;margin:0 2px 2px 1px;border-radius:8px;font-size:19px;align-self:flex-end}
        .bar{height:57px;flex:0 0 57px;display:flex;align-items:center;gap:7px;padding:7px 12px;background:var(--bar-bg);border-bottom:1px solid var(--line);box-shadow:0 5px 18px rgba(0,0,0,.22);backdrop-filter:blur(14px)}.brand{display:flex;align-items:center;gap:7px;padding:0 5px 0 1px;white-space:nowrap;font-weight:800}.logo{width:28px;height:28px;display:grid;place-items:center;border-radius:9px;color:#101629;font-weight:900;background:linear-gradient(135deg,var(--accent),var(--accent2))}.bar-btn{width:33px;height:33px;flex:0 0 33px;font-size:18px}.downloads-trigger{position:relative}.downloads-badge{position:absolute;right:3px;top:3px;width:7px;height:7px;border-radius:50%;background:#75e0bd;box-shadow:0 0 0 2px var(--bar-bg);display:none}.downloads-badge.active{display:block;animation:download-pulse 1.3s ease-in-out infinite}@keyframes download-pulse{50%{opacity:.35;transform:scale(.75)}}.address-wrap{flex:0 1 195px;width:min(17vw,195px);max-width:195px;min-width:145px;height:37px;margin-left:auto;display:flex;align-items:center;gap:7px;padding:0 8px 0 10px;border:1px solid var(--line);border-radius:12px;background:var(--field)}.lock{color:#7dd9bd;font-size:13px}input{min-width:0;color:var(--fg);font:13px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}#address{flex:1;width:100%;border:0;outline:0;background:transparent}#address::selection{background:#526b9e}.address-go{width:27px;height:27px;flex:0 0 27px;border:0;border-radius:8px;color:var(--accent2);background:var(--btn);font-size:15px}.vpn-trigger{color:#b9a2ff;border-color:rgba(167,139,250,.35)}.vpn-trigger:hover{background:rgba(133,94,220,.2)}.pin-button.active{color:#f7ce69;background:#383047;border-color:#80633d}.pin-button:disabled{opacity:.35;cursor:default}
        .pinsbar{min-height:29px;display:none;align-items:center;gap:7px;padding:3px 11px;background:var(--sub-bg);border-bottom:1px solid var(--line);overflow-x:auto;white-space:nowrap;scrollbar-width:thin}.pinsbar.visible{display:flex}.pins-label{flex:0 0 auto;color:var(--muted);font-size:10px;font-weight:800;letter-spacing:.5px;text-transform:uppercase}.pin-item{height:23px;flex:0 0 auto;display:flex;align-items:center;overflow:hidden;border:1px solid var(--line);border-radius:8px;background:var(--btn)}.pin-open{max-width:175px;height:21px;padding:0 8px;display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;border:0;border-radius:0;background:transparent;color:var(--fg);font:11px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;text-align:left}.pin-remove{width:20px;height:21px;flex:0 0 20px;border:0;border-left:1px solid var(--line);border-radius:0;background:transparent;color:var(--muted);font-size:13px}
        .compact .tab{height:27px;min-width:80px;padding:0 5px}.compact.tabsbar{height:34px;flex-basis:34px}.compact .tab-add{height:25px;width:25px;flex-basis:25px}
        .menu-panel{position:absolute;z-index:40;right:12px;top:97px;width:250px;padding:7px;border:1px solid var(--line);border-radius:14px;background:var(--bar-bg);box-shadow:0 18px 55px rgba(0,0,0,.42);display:none;pointer-events:auto}.menu-panel.open{display:block}.menu-item{width:100%;height:40px;display:flex;align-items:center;gap:11px;padding:0 12px;border:0;border-radius:9px;background:transparent;text-align:left;font-size:13px}.menu-item span:first-child{width:20px;text-align:center;color:var(--accent2)}.menu-item kbd{margin-left:auto;color:var(--muted);font:10px "Segoe UI",sans-serif}.zoom-row{height:45px;display:flex;align-items:center;gap:8px;padding:0 10px;color:var(--muted);font-size:12px}.zoom-row strong{min-width:42px;text-align:center;color:var(--fg)}.zoom-row button{width:28px;height:28px;font-size:15px}.zoom-row span{flex:1}.find-panel{position:fixed;z-index:2147483647;top:104px;right:14px;width:min(410px,calc(100vw - 28px));height:46px;display:none;align-items:center;gap:7px;padding:6px;border:1px solid var(--line);border-radius:13px;background:var(--bar-bg);box-shadow:0 18px 55px rgba(0,0,0,.4);pointer-events:auto}.find-panel.open{display:flex}.find-panel input{height:32px;min-width:0;flex:1;padding:0 9px;border:1px solid var(--line);border-radius:8px;outline:0;background:var(--field)}.find-panel span{max-width:70px;color:var(--muted);font-size:10px;white-space:nowrap}.find-panel button{width:30px;height:30px}.menu-divider{height:1px;margin:6px 3px;background:var(--line)}
        .overlay{position:fixed;inset:0;z-index:2147483647;display:none;align-items:center;justify-content:center;padding:20px;background:rgba(4,7,15,.68);backdrop-filter:blur(7px);pointer-events:auto}.overlay.open{display:flex}.panel{width:min(940px,100%);height:min(720px,calc(100vh - 40px));display:flex;overflow:hidden;border:1px solid var(--line);border-radius:20px;color:var(--fg);background:var(--bar-bg);box-shadow:0 28px 90px rgba(0,0,0,.56)}.settings-nav{width:218px;flex:0 0 218px;display:flex;flex-direction:column;padding:20px 12px;background:var(--sub-bg);border-right:1px solid var(--line)}.settings-brand{display:flex;align-items:center;gap:10px;margin:0 7px 24px;font-weight:800;font-size:15px}.settings-brand .logo{width:33px;height:33px}.nav-caption{padding:0 10px 8px;color:var(--muted);font-size:10px;font-weight:800;letter-spacing:.8px;text-transform:uppercase}.nav-item{height:39px;display:flex;align-items:center;gap:10px;padding:0 11px;margin:2px 0;border:0;border-radius:9px;background:transparent;text-align:left;font-size:13px;color:var(--muted)}.nav-item.active{color:var(--fg);background:var(--active);box-shadow:inset 3px 0 var(--accent)}.nav-item span:first-child{width:20px;text-align:center;font-size:16px}.settings-content{min-width:0;flex:1;display:flex;flex-direction:column}.settings-head{height:64px;flex:0 0 64px;display:flex;align-items:center;justify-content:space-between;padding:0 25px;border-bottom:1px solid var(--line)}.settings-head h2{margin:0;font-size:19px;font-weight:750}.settings-scroll{flex:1;overflow:auto;padding:21px 26px}.settings-page{display:none;max-width:650px}.settings-page.active{display:block}.page-intro{margin:0 0 19px;color:var(--muted);font-size:12px;line-height:1.5}.setting{display:grid;grid-template-columns:1fr minmax(150px,220px);align-items:center;gap:18px;padding:14px 0;border-bottom:1px solid var(--line)}.setting strong{display:block;font-size:13px}.setting small{display:block;margin-top:5px;color:var(--muted);font-size:11px;line-height:1.45}.setting select,.setting input[type=color],.setting input[type=text]{width:100%;height:38px;border:1px solid var(--line);border-radius:10px;color:var(--fg);background:var(--field);padding:0 10px;font:12px "Segoe UI",sans-serif}.setting input[type=color]{padding:4px}.setting input[type=checkbox]{width:18px;height:18px;justify-self:end;accent-color:var(--accent)}.setting button,.settings-actions button,.download-actions button,.download-row button{height:34px;width:auto;flex:0 0 auto;padding:0 12px;font:12px "Segoe UI",sans-serif}.settings-actions{height:61px;flex:0 0 61px;display:flex;justify-content:flex-end;align-items:center;gap:8px;padding:0 24px;border-top:1px solid var(--line)}.settings-actions .save{color:#101629;border:0;background:linear-gradient(135deg,var(--accent2),var(--accent));font-weight:800}.settings-status{min-height:16px;margin:0 25px 7px;color:var(--accent2);font-size:11px}
        .downloads-panel{position:fixed;z-index:2147483647;right:14px;top:104px;width:min(470px,calc(100vw - 28px));max-height:calc(100vh - 125px);display:none;flex-direction:column;overflow:hidden;border:1px solid var(--line);border-radius:16px;background:var(--bar-bg);box-shadow:0 22px 70px rgba(0,0,0,.5);pointer-events:auto}.downloads-panel.open{display:flex}.downloads-head{height:56px;flex:0 0 56px;display:flex;align-items:center;justify-content:space-between;padding:0 16px;border-bottom:1px solid var(--line)}.downloads-head strong{font-size:15px}.downloads-actions{display:flex;gap:7px}.downloads-actions button{width:auto;height:30px;padding:0 9px;font-size:11px}.downloads-list{overflow:auto;padding:8px}.download-empty{padding:25px 14px;text-align:center;color:var(--muted);font-size:12px}.download-row{padding:12px;margin:6px 0;border:1px solid var(--line);border-radius:12px;background:var(--sub-bg)}.download-top{display:flex;align-items:center;justify-content:space-between;gap:10px}.download-name{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12px;font-weight:700}.download-state{flex:0 0 auto;color:var(--muted);font-size:10px}.download-meta{margin-top:5px;color:var(--muted);font-size:10px}.progress-track{height:5px;margin-top:10px;border-radius:99px;background:var(--field);overflow:hidden}.progress-fill{height:100%;width:100%;border-radius:99px;background:linear-gradient(90deg,var(--accent),var(--accent2))}.progress-fill.indeterminate{width:34%;animation:download-move 1.15s ease-in-out infinite alternate}@keyframes download-move{from{transform:translateX(0)}to{transform:translateX(195%)}}.download-actions{display:flex;gap:7px;margin-top:9px}.download-actions button{height:28px;font-size:10px}
        .companion{position:fixed;right:8px;bottom:8px;z-index:2147483646;display:flex;align-items:flex-end;gap:4px;pointer-events:none;filter:drop-shadow(0 8px 20px rgba(0,0,0,.34));transition:opacity .2s,transform .2s}.companion.hidden{display:none}.companion-avatar{position:relative;perspective:900px;transform-style:preserve-3d;pointer-events:auto;width:142px;height:208px;flex:0 0 142px;padding:0;border:0;background:transparent;overflow:visible;cursor:pointer}.companion-avatar:hover{transform:translateY(-3px) rotateY(-2deg)}#companion-canvas{display:block;width:142px;height:208px;background:transparent;transform-style:preserve-3d;transform-origin:50% 82%;animation:avatar-float 6.8s ease-in-out infinite;filter:drop-shadow(0 10px 18px rgba(0,0,0,.2))}.companion-fallback{display:none;width:142px;height:208px;background-image:url("__EBLAN_COMPANION_DATA__");background-size:200% 200%;background-position:0 0;animation:companion-idle 7s steps(1,end) infinite,avatar-float 6.8s ease-in-out infinite}@keyframes companion-idle{0%,21%{background-position:0 0}22%,45%{background-position:100% 0}46%,69%{background-position:0 100%}70%,100%{background-position:100% 100%}}@keyframes avatar-float{0%,100%{transform:translate3d(0,0,0) rotateY(-4deg) rotateX(1deg)}50%{transform:translate3d(0,-7px,12px) rotateY(5deg) rotateX(-1deg)}}.companion-label{pointer-events:none;position:absolute;right:145px;bottom:17px;padding:7px 10px;border:1px solid var(--line);border-radius:12px 12px 3px 12px;color:var(--fg);background:var(--bar-bg);font:11px "Segoe UI",sans-serif;white-space:nowrap}.companion-close{pointer-events:auto;position:absolute;right:4px;top:-3px;width:23px;height:23px;border-radius:8px;font-size:13px}.ai-panel{position:fixed;right:156px;bottom:12px;z-index:50;width:min(360px,calc(100vw - 180px));height:min(470px,calc(100vh - 40px));display:none;flex-direction:column;overflow:hidden;border:1px solid var(--line);border-radius:17px;color:var(--fg);background:var(--bar-bg);box-shadow:0 22px 65px rgba(0,0,0,.48);pointer-events:auto}.ai-panel.open{display:flex}.ai-head{height:52px;flex:0 0 52px;display:flex;align-items:center;justify-content:space-between;padding:0 13px;border-bottom:1px solid var(--line)}.ai-head strong{font-size:13px}.ai-head small{display:block;margin-top:3px;color:var(--muted);font-size:10px}.ai-messages{flex:1;overflow:auto;padding:12px;display:flex;flex-direction:column;gap:9px}.ai-message{max-width:91%;padding:9px 11px;border:1px solid var(--line);border-radius:12px;background:var(--sub-bg);font:12px/1.5 "Segoe UI",sans-serif;white-space:pre-wrap;overflow-wrap:anywhere}.ai-message.user{align-self:flex-end;background:var(--active);border-color:color-mix(in srgb,var(--accent) 45%,var(--line))}.ai-message.assistant{align-self:flex-start}.ai-compose{flex:0 0 auto;padding:10px;border-top:1px solid var(--line);display:flex;gap:7px;align-items:flex-end}.ai-compose textarea{flex:1;min-width:0;min-height:40px;max-height:100px;resize:vertical;padding:9px;border:1px solid var(--line);border-radius:10px;color:var(--fg);background:var(--field);font:12px/1.4 "Segoe UI",sans-serif}.ai-compose button{width:38px;height:38px;flex:0 0 38px;color:#101629;border:0;background:linear-gradient(135deg,var(--accent2),var(--accent));font-weight:800}.ai-compose button:disabled{opacity:.45;cursor:default}.ai-status{padding:0 12px 8px;color:var(--muted);font-size:10px}.ai-empty{color:var(--muted);font-size:11px;line-height:1.55;padding:6px 2px}
        @media(max-width:760px){.brand span:last-child{display:none}.bar{gap:4px;padding:6px}.bar-btn{width:29px;flex-basis:29px}.address-wrap{flex-basis:150px;width:150px;min-width:120px;padding:0 5px 0 7px}.tab{min-width:78px;flex-basis:120px}.settings-nav{width:160px;flex-basis:160px}.settings-scroll{padding:15px}.setting{grid-template-columns:1fr 130px}.companion-avatar{width:112px;height:166px;flex-basis:112px}#companion-canvas,.companion-fallback{width:112px;height:166px}.companion-label{right:112px}.ai-panel{right:122px;width:min(330px,calc(100vw - 140px))}}
        @media(max-width:520px){.address-wrap{flex-basis:125px;width:125px;min-width:105px}.settings-nav{width:54px;flex-basis:54px;padding:12px 6px}.settings-brand span,.nav-caption,.nav-item span:last-child{display:none}.nav-item{justify-content:center;padding:0}.nav-item span:first-child{width:auto}.settings-head{padding:0 14px}.settings-head h2{font-size:15px}.settings-scroll{padding:12px}.setting{grid-template-columns:1fr;gap:8px}.setting input[type=checkbox]{justify-self:start}.settings-actions{padding:0 10px}.companion-avatar{width:90px;height:135px;flex-basis:90px}#companion-canvas,.companion-fallback{width:90px;height:135px}.companion-label{display:none}.ai-panel{right:98px;width:min(320px,calc(100vw - 110px))}}
      </style>
      <div class="chrome">
        <div class="tabsbar" id="tabsbar"><div class="tabs-list" id="tabs-list"></div></div>
        <div class="bar">
          <div class="brand"><div class="logo">E</div><span>EblanBrowser</span></div>
          <button class="bar-btn" id="back" title="Назад (Alt+←)" aria-label="Назад">‹</button>
          <button class="bar-btn" id="forward" title="Вперёд (Alt+→)" aria-label="Вперёд">›</button>
          <button class="bar-btn" id="reload" title="Перезагрузить (Ctrl+R)" aria-label="Перезагрузить">⟳</button>
          <button class="bar-btn" id="home" title="Домашняя страница" aria-label="Домой">⌂</button>
          <form class="address-wrap" id="address-form" role="search"><span class="lock">⌑</span><input id="address" type="text" spellcheck="false" autocomplete="off" placeholder="Адрес или поиск в Яндексе" aria-label="Адрес или поисковый запрос"><button class="address-go" id="address-go" type="submit" title="Перейти или искать">➜</button></form>
          <button class="bar-btn pin-button" id="pin" title="Закрепить страницу (Ctrl+D)" aria-label="Закрепить страницу">☆</button>
          <button class="bar-btn downloads-trigger" id="downloads-button" title="Загрузки" aria-label="Загрузки"><span>↓</span><i id="downloads-badge" class="downloads-badge" aria-hidden="true"></i></button>
          <button class="bar-btn vpn-trigger" id="vpn-button" title="Happ VPN" aria-label="VPN">◈</button>
          <button class="bar-btn" id="menu-button" title="Меню браузера" aria-label="Меню">⋮</button>
        </div>
        <div class="pinsbar" id="pinsbar"><span class="pins-label">Закреплено</span><div id="pins-items" style="display:flex;align-items:center;gap:6px"></div></div>
        <div class="menu-panel" id="menu-panel">
          <button class="menu-item" id="menu-newtab"><span>＋</span><span>Новая вкладка <kbd>Ctrl+T</kbd></span></button>
          <div class="zoom-row"><span>Масштаб</span><button id="zoom-out" title="Уменьшить">−</button><strong id="zoom-label">100%</strong><button id="zoom-in" title="Увеличить">＋</button><button id="zoom-reset" title="Сбросить">↺</button></div>
          <div class="menu-divider"></div>
          <button class="menu-item" id="menu-downloads"><span>↓</span><span>Загрузки <kbd>Ctrl+J</kbd></span></button>
          <button class="menu-item" id="menu-find"><span>⌕</span><span>Найти на странице <kbd>Ctrl+F</kbd></span></button>
          <button class="menu-item" id="menu-print"><span>▣</span><span>Печать <kbd>Ctrl+P</kbd></span></button>
          <button class="menu-item" id="menu-clear-data"><span>⌫</span><span>Удалить данные браузера</span></button>
          <div class="menu-divider"></div>
          <button class="menu-item" id="menu-vpn"><span>◈</span><span>Happ VPN</span></button>
          <button class="menu-item" id="menu-settings"><span>⚙</span><span>Настройки</span></button>
          <button class="menu-item" id="menu-home"><span>⌂</span><span>Домашняя страница</span></button>
        </div>
        <div class="find-panel" id="find-panel"><input id="find-query" type="search" placeholder="Найти на странице" aria-label="Найти на странице"><span id="find-status"></span><button id="find-prev" title="Предыдущее совпадение">↑</button><button id="find-next" title="Следующее совпадение">↓</button><button id="find-close" title="Закрыть">×</button></div>
      </div>
      <div class="downloads-panel" id="downloads-panel">
        <div class="downloads-head"><strong>Загрузки</strong><div class="downloads-actions"><button id="open-download-folder">Папка</button><button id="clear-downloads">Очистить</button><button id="close-downloads" aria-label="Закрыть">×</button></div></div>
        <div class="downloads-list" id="downloads-list"><div class="download-empty">Здесь появятся загруженные файлы.</div></div>
      </div>
      <div class="overlay" id="settings-overlay" role="dialog" aria-modal="true" aria-label="Настройки EblanBrowser">
        <div class="panel">
          <aside class="settings-nav">
            <div class="settings-brand"><div class="logo">E</div><span>Настройки</span></div>
            <div class="nav-caption">Браузер</div>
            <button class="nav-item active" data-page="general"><span>⚙</span><span>Основные</span></button>
            <button class="nav-item" data-page="appearance"><span>◐</span><span>Внешний вид</span></button>
            <button class="nav-item" data-page="downloads"><span>↓</span><span>Загрузки</span></button>
            <button class="nav-item" data-page="privacy"><span>◇</span><span>Конфиденциальность</span></button>
            <button class="nav-item" data-page="vpn"><span>◈</span><span>VPN и Happ</span></button>
            <button class="nav-item" data-page="ai"><span>✦</span><span>Нейросеть</span></button>
            <button class="nav-item" data-page="about"><span>ⓘ</span><span>О программе</span></button>
          </aside>
          <section class="settings-content">
            <header class="settings-head"><h2 id="settings-title">Основные</h2><button id="close-settings" title="Закрыть">×</button></header>
            <div class="settings-scroll">
              <section class="settings-page active" data-section="general">
                <p class="page-intro">Основные параметры EblanBrowser: поиск, стартовая страница и системная интеграция.</p>
                <div class="setting"><span><strong>Поисковая система</strong><small>Используется в адресной строке и на новой вкладке.</small></span><select id="setting-search"><option value="yandex">Яндекс</option><option value="google">Google</option><option value="duckduckgo">DuckDuckGo</option></select></div>
                <div class="setting"><span><strong>Открывать новую вкладку</strong><small>Выбери домашнюю страницу или поиск Яндекса.</small></span><select id="setting-newtab"><option value="home">Домашняя страница</option><option value="yandex">Яндекс</option></select></div>
                <div class="setting"><span><strong>Браузер по умолчанию</strong><small>Зарегистрировать EblanBrowser и открыть системный выбор приложений Windows.</small></span><button id="default-browser">Назначить</button></div>
              </section>
              <section class="settings-page" data-section="appearance">
                <p class="page-intro">Настрой интерфейс браузера под себя. Изменения можно сохранить внизу окна.</p>
                <div class="setting"><span><strong>Тема оформления</strong><small>Цвет панели вкладок, адресной строки и домашних элементов.</small></span><select id="setting-theme"><option value="midnight">Фиолетовая ночь</option><option value="light">Светлая</option><option value="forest">Лесная</option><option value="ocean">Океан</option><option value="rose">Розовая</option></select></div>
                <div class="setting"><span><strong>Акцентный цвет</strong><small>Активная вкладка, подсветка и основные кнопки.</small></span><input id="setting-accent" type="color" value="#a78bfa"></div>
                <div class="setting"><span><strong>Фон новой вкладки</strong><small>Выбери фон домашней страницы.</small></span><select id="setting-home-background"><option value="aurora">Северное сияние</option><option value="graphite">Графит</option><option value="forest">Лес</option><option value="ocean">Океан</option><option value="sunset">Закат</option></select></div>
                <div class="setting"><span><strong>Своя картинка фона</strong><small>Необязательно. Укажи HTTPS-ссылку на изображение.</small></span><input id="setting-home-background-image" type="text" placeholder="https://example.com/image.jpg"></div>
                <div class="setting"><span><strong>Масштаб страницы</strong><small>Масштаб страниц в диапазоне от 50% до 200%.</small></span><select id="setting-zoom"><option value="0.5">50%</option><option value="0.6">60%</option><option value="0.7">70%</option><option value="0.8">80%</option><option value="0.9">90%</option><option value="1">100%</option><option value="1.1">110%</option><option value="1.2">120%</option><option value="1.3">130%</option><option value="1.4">140%</option><option value="1.5">150%</option><option value="1.6">160%</option><option value="1.7">170%</option><option value="1.8">180%</option><option value="1.9">190%</option><option value="2">200%</option></select></div>
                <div class="setting"><span><strong>Компактные вкладки</strong><small>Уменьшить высоту вкладок и расстояния между ними.</small></span><input id="setting-compact" type="checkbox"></div>
                <div class="setting"><span><strong>Показывать панель закреплённых</strong><small>Панель под адресной строкой. Плиток быстрого доступа на домашней странице нет.</small></span><input id="setting-pins" type="checkbox" checked></div>
                <div class="setting"><span><strong>Анимированная помощница</strong><small>Небольшой персонаж справа внизу с лёгкой анимацией.</small></span><input id="setting-companion" type="checkbox" checked></div>
              </section>
              <section class="settings-page" data-section="downloads">
                <p class="page-intro">Загружаемые файлы сохраняются в стандартную папку «Загрузки» Windows. Здесь можно открыть её и посмотреть историю.</p>
                <div class="setting"><span><strong>Папка загрузок</strong><small id="downloads-location">Загрузка папки…</small></span><button id="open-folder-settings">Открыть папку</button></div>
                <div class="setting"><span><strong>История загрузок</strong><small>Открыть список файлов и их состояние.</small></span><button id="show-downloads-settings">Открыть</button></div>
              </section>
              <section class="settings-page" data-section="privacy">
                <p class="page-intro">Управляй данными сайтов. Запросы к камере, микрофону и геолокации обрабатываются движком WebView.</p>
                <div class="setting"><span><strong>Удалить cookies и кэш</strong><small>Очистить данные сайтов в активном профиле браузера.</small></span><button id="clear-data">Очистить</button></div>
                <div class="setting"><span><strong>Разрешения сайтов</strong><small>Сайты могут запрашивать доступ к камере, микрофону, геолокации и уведомлениям. Решение зависит от системного WebView.</small></span><span style="color:var(--muted);font-size:11px;text-align:right">По запросу сайта</span></div>
              </section>
              <section class="settings-page" data-section="vpn">
                <p class="page-intro">EblanBrowser может передать конфигурацию или ссылку подписки в установленное приложение Happ. Сам VPN-движок и серверы предоставляет Happ/твой провайдер, а не браузер.</p>
                <div class="setting"><span><strong>Ссылка на подписку или профиль</strong><small>Поддерживаются HTTPS-подписки и ссылки VLESS, VMess, Trojan, Shadowsocks, SOCKS, а также happ://crypto.</small></span><input id="happ-link" type="text" placeholder="https://… или vless://…"></div>
                <div class="setting"><span><strong>Импортировать в Happ</strong><small>Откроется Happ, если оно установлено и зарегистрировало ссылку.</small></span><button id="happ-import">Импорт</button></div>
                <div class="setting"><span><strong>Happ</strong><small>Официальная страница приложения и загрузки.</small></span><button id="happ-site">Открыть сайт</button></div>
                <p class="page-intro">Подключение и выбор сервера выполняются в Happ. Браузер не показывает фиктивный статус VPN.</p>
              </section>
              <section class="settings-page" data-section="ai">
                <p class="page-intro">Подключи нейросеть для помощницы EblanBrowser. Модель работает через локальную Ollama или совместимый облачный API; веса модели в браузер не встроены. Помощница отправляет модели только текст, который ты вводишь в её чат.</p>
                <div class="setting"><span><strong>API endpoint</strong><small>Для Ollama обычно http://localhost:11434/v1. Для облачного сервиса укажи его OpenAI-compatible адрес.</small></span><input id="setting-ai-endpoint" type="text" placeholder="http://localhost:11434/v1"></div>
                <div class="setting"><span><strong>Модель</strong><small>Например qwen2.5:7b, llama3.1 или имя модели провайдера.</small></span><input id="setting-ai-model" type="text" placeholder="qwen2.5:7b"></div>
                <div class="setting"><span><strong>API key</strong><small id="ai-key-note">Необязательно для локальной Ollama. Ключ хранится в локальном settings.json профиля EblanBrowser и не передаётся веб-страницам.</small></span><input id="setting-ai-key" type="password" autocomplete="new-password" placeholder="Вставь API key"></div>
                <div class="setting"><span><strong>Удалить сохранённый ключ</strong><small>Удаляет ключ из локальных настроек браузера.</small></span><input id="setting-ai-clear" type="checkbox"></div>
                <p class="page-intro">Для локальной работы установи Ollama, скачай модель командой <code>ollama pull qwen2.5:7b</code> и оставь Ollama запущенной. Для облачного API потребуется собственный ключ.</p>
              </section>
              <section class="settings-page" data-section="about">
                <p class="page-intro">EblanBrowser 0.6.1</p>
                <div class="setting"><span><strong>Движок страниц</strong><small>Системный WebView2 на Windows (Microsoft Edge Chromium). Версия зависит от установленного WebView2 Runtime.</small></span><span style="color:var(--muted);font-size:11px;text-align:right">WebView2</span></div>
                <div class="setting"><span><strong>Управление вкладками</strong><small>Каждая вкладка — отдельный WebView; профиль и cookies общие.</small></span><span style="color:var(--muted);font-size:11px;text-align:right">До 30 вкладок</span></div>
                <div class="setting"><span><strong>Горячие клавиши</strong><small>Ctrl+T — новая · Ctrl+W — закрыть · Ctrl+Tab — следующая · Ctrl+L — адрес · Ctrl+J — загрузки · Alt+, — настройки.</small></span><span style="color:var(--muted);font-size:11px;text-align:right">Справка</span></div>
              </section>
            </div>
            <div class="settings-status" id="settings-status" aria-live="polite"></div>
            <footer class="settings-actions"><button id="reset-settings">Сбросить</button><button id="cancel-settings">Закрыть</button><button class="save" id="save-settings">Сохранить</button></footer>
          </section>
        </div>
      </div>
      <div class="companion" id="companion">
        <section class="ai-panel" id="ai-panel" aria-label="AI помощница">
          <header class="ai-head"><div><strong>Помощница EblanBrowser</strong><small>Личный AI-ассистент</small></div><button id="ai-close" title="Закрыть чат">×</button></header>
          <div class="ai-messages" id="ai-messages"><div class="ai-empty">Привет! Я — помощница EblanBrowser. Подключи локальную Ollama или совместимый API в Настройках → Нейросеть, и мы сможем общаться.</div></div>
          <div class="ai-status" id="ai-status">Отправляется только текст твоих сообщений.</div>
          <form class="ai-compose" id="ai-form"><textarea id="ai-input" rows="2" placeholder="Напиши сообщение…" aria-label="Сообщение помощнице"></textarea><button id="ai-send" type="submit" title="Отправить">➤</button></form>
        </section>
        <div class="companion-label">Eblan AI · нажми, чтобы поговорить</div>
        <button class="companion-avatar" id="companion-avatar" type="button" title="Открыть AI-помощницу"><canvas id="companion-canvas" width="284" height="416" aria-label="Анимированная 3D-аниме помощница"></canvas><span class="companion-fallback" id="companion-fallback"></span></button>
        <button class="companion-close" id="companion-hide" title="Скрыть помощницу">×</button>
      </div>
    `;
    document.documentElement.appendChild(host);
    const $ = id => shadow.getElementById(id);
    const address = $('address');
    let chromeLayoutReady = document.readyState !== 'loading';
    let browserData = {settings:{theme:'midnight',accent_color:'#a78bfa',search_engine:'yandex',compact_tabs:false,show_pinned_bar:true,show_companion:true,new_tab:'home',zoom_level:1,home_background:'aurora',home_background_image:'',ai_endpoint:'http://localhost:11434/v1',ai_model:'qwen2.5:7b',ai_key_configured:false},pinned_pages:[],tabs:[],downloads:[],active_tab_id:TAB_ID};
    const post = message => { if(window.ipc && typeof window.ipc.postMessage==='function') { try { window.ipc.postMessage(JSON.stringify({...message,tab_id:TAB_ID,ipc_token:IPC_TOKEN})); return true; } catch (_) {} } return false; };
    const setStatus = message => { $('settings-status').textContent=message||''; };
    const aiHistory=[];
    const addAiMessage=(role,text)=>{const node=document.createElement('div');node.className='ai-message '+(role==='user'?'user':'assistant');node.textContent=text;$('ai-messages').append(node);$('ai-messages').scrollTop=$('ai-messages').scrollHeight;};
    window.__eblanAiReply=reply=>{const text=String(reply||'Не удалось получить ответ.');aiHistory.push({role:'assistant',content:text});addAiMessage('assistant',text);$('ai-status').textContent='Готова помочь.';$('ai-send').disabled=false;};
    const initCompanion3D=()=>{
      const canvas=$('companion-canvas');if(!canvas)return;
      const gl=canvas.getContext('webgl',{alpha:true,antialias:true,premultipliedAlpha:false});
      if(!gl){$('companion-fallback').style.display='block';return;}
      const compile=(type,source)=>{const shader=gl.createShader(type);gl.shaderSource(shader,source);gl.compileShader(shader);if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS)){console.warn(gl.getShaderInfoLog(shader));return null;}return shader;};
      const vs=compile(gl.VERTEX_SHADER,'attribute vec3 aPosition;attribute vec3 aNormal;uniform mat4 uMvp;uniform mat4 uModel;varying vec3 vNormal;void main(){vNormal=normalize((uModel*vec4(aNormal,0.0)).xyz);gl_Position=uMvp*vec4(aPosition,1.0);}');
      const fs=compile(gl.FRAGMENT_SHADER,'precision mediump float;uniform vec4 uColor;varying vec3 vNormal;void main(){vec3 n=normalize(vNormal);vec3 light=normalize(vec3(-0.45,0.75,0.9));float d=max(dot(n,light),0.0);float rim=pow(1.0-max(dot(n,vec3(0.0,0.0,1.0)),0.0),2.0);vec3 c=uColor.rgb*(0.62+0.38*d)+vec3(0.18,0.12,0.34)*rim*0.45;gl_FragColor=vec4(c,uColor.a);}');
      if(!vs||!fs){$('companion-fallback').style.display='block';return;}
      const program=gl.createProgram();gl.attachShader(program,vs);gl.attachShader(program,fs);gl.linkProgram(program);if(!gl.getProgramParameter(program,gl.LINK_STATUS)){$('companion-fallback').style.display='block';return;}gl.useProgram(program);
      const loc={pos:gl.getAttribLocation(program,'aPosition'),normal:gl.getAttribLocation(program,'aNormal'),mvp:gl.getUniformLocation(program,'uMvp'),model:gl.getUniformLocation(program,'uModel'),color:gl.getUniformLocation(program,'uColor')};
      const positions=[],normals=[],indices=[];const lat=22,lon=30;
      for(let y=0;y<=lat;y++){const v=y/lat,phi=v*Math.PI;for(let x=0;x<=lon;x++){const u=x/lon,theta=u*Math.PI*2;const px=-Math.cos(theta)*Math.sin(phi),py=Math.cos(phi),pz=Math.sin(theta)*Math.sin(phi);positions.push(px,py,pz);normals.push(px,py,pz);}}
      for(let y=0;y<lat;y++)for(let x=0;x<lon;x++){const a=y*(lon+1)+x,b=a+lon+1;indices.push(a,b,a+1,b,b+1,a+1);}
      const pb=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,pb);gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(positions),gl.STATIC_DRAW);gl.enableVertexAttribArray(loc.pos);gl.vertexAttribPointer(loc.pos,3,gl.FLOAT,false,0,0);
      const nb=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,nb);gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(normals),gl.STATIC_DRAW);gl.enableVertexAttribArray(loc.normal);gl.vertexAttribPointer(loc.normal,3,gl.FLOAT,false,0,0);
      const ib=gl.createBuffer();gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,ib);gl.bufferData(gl.ELEMENT_ARRAY_BUFFER,new Uint16Array(indices),gl.STATIC_DRAW);
      const I=()=>new Float32Array([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]);
      const mul=(a,b)=>{const o=new Float32Array(16);for(let c=0;c<4;c++)for(let r=0;r<4;r++)o[c*4+r]=a[r]*b[c*4]+a[4+r]*b[c*4+1]+a[8+r]*b[c*4+2]+a[12+r]*b[c*4+3];return o;};
      const T=(x,y,z)=>{const m=I();m[12]=x;m[13]=y;m[14]=z;return m;};
      const S=(x,y,z)=>{const m=I();m[0]=x;m[5]=y;m[10]=z;return m;};
      const RX=a=>{const m=I(),c=Math.cos(a),q=Math.sin(a);m[5]=c;m[6]=q;m[9]=-q;m[10]=c;return m;};
      const RY=a=>{const m=I(),c=Math.cos(a),q=Math.sin(a);m[0]=c;m[2]=-q;m[8]=q;m[10]=c;return m;};
      const RZ=a=>{const m=I(),c=Math.cos(a),q=Math.sin(a);m[0]=c;m[1]=q;m[4]=-q;m[5]=c;return m;};
      const perspective=(fov,aspect,near,far)=>{const f=1/Math.tan(fov/2),m=new Float32Array(16);m[0]=f/aspect;m[5]=f;m[10]=(far+near)/(near-far);m[11]=-1;m[14]=(2*far*near)/(near-far);return m;};
      const hex=h=>{const v=parseInt(h.replace('#',''),16);return [((v>>16)&255)/255,((v>>8)&255)/255,(v&255)/255,1];};
      const colors={skin:'#f3c9c1',hair:'#251538',hair2:'#3c1f62',hood:'#27164a',hood2:'#4a2d78',white:'#fff2f5',iris:'#9b62f5',pupil:'#241333',shine:'#ffffff',blush:'#e99ba8',mouth:'#9f536f',cyan:'#52d9dc'};
      const view=T(0,-0.05,-5.7);gl.enable(gl.DEPTH_TEST);gl.enable(gl.BLEND);gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);gl.clearColor(0,0,0,0);
      const draw=(x,y,z,sx,sy,sz,color,rx=0,ry=0,rz=0)=>{let model=mul(T(x,y,z),RZ(rz));model=mul(model,RY(ry));model=mul(model,RX(rx));model=mul(model,S(sx,sy,sz));const vp=mul(perspective(0.55,canvas.width/canvas.height,0.1,50),view);gl.uniformMatrix4fv(loc.model,false,model);gl.uniformMatrix4fv(loc.mvp,false,mul(vp,model));gl.uniform4fv(loc.color,hex(color));gl.drawElements(gl.TRIANGLES,indices.length,gl.UNSIGNED_SHORT,0);};
      let running=true;const resize=()=>{const rect=canvas.getBoundingClientRect(),dpr=Math.min(window.devicePixelRatio||1,2),w=Math.max(1,Math.round(rect.width*dpr)),h=Math.max(1,Math.round(rect.height*dpr));if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h;}};
      const render=now=>{if(!running)return;resize();gl.viewport(0,0,canvas.width,canvas.height);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);const bob=Math.sin(now*.0014)*.035,tilt=Math.sin(now*.00075)*.055,sway=Math.sin(now*.0011)*.07;const blink=(now%3900)<125?.035:1;
        // Hair behind the head and long side locks.
        draw(0,.66,-.16,.83,1.10,.58,colors.hair,0,0,tilt*.3);
        draw(-.73,.02,.02,.23,1.02,.24,colors.hair2,.04,0,-.08+sway*.45);draw(.73,.02,.02,.23,1.02,.24,colors.hair2,-.04,0,.08-sway*.45);
        // Hoodie shoulders, torso and neck.
        draw(0,-1.02+bob,-.02,.78,.86,.48,colors.hood,0,0,0);draw(-.57,-.72,.05,.38,.48,.4,colors.hood2,0,0,-.25);draw(.57,-.72,.05,.38,.48,.4,colors.hood2,0,0,.25);
        draw(0,-.22,.25,.23,.31,.22,colors.skin);draw(0,.61+bob,.28,.67,.87,.43,colors.skin,tilt,0,0);
        // Crown, bangs and face-framing strands.
        draw(0,1.25+bob,.22,.79,.63,.54,colors.hair,0,0,tilt*.35);draw(-.46,1.19+bob,.55,.24,.50,.16,colors.hair2,0,0,-.30);draw(-.16,1.32+bob,.62,.22,.42,.15,colors.hair,0,0,-.10);draw(.18,1.31+bob,.62,.23,.43,.15,colors.hair2,0,0,.12);draw(.48,1.18+bob,.54,.22,.50,.16,colors.hair,0,0,.32);
        draw(-.58,.53+bob,.58,.14,.67,.14,colors.hair2,0,0,-.10+sway*.2);draw(.58,.53+bob,.58,.14,.67,.14,colors.hair2,0,0,.10-sway*.2);
        // Eyes, irises, highlights, blush and mouth.
        for(const x of [-.27,.27]){draw(x,.67+bob,.685,.125,.16*blink,.045,colors.white);draw(x,.65+bob,.724,.064,.095*blink,.025,colors.iris);draw(x,.65+bob,.746,.030,.060*blink,.015,colors.pupil);draw(x-.018,.69+bob,.761,.018,.024*blink,.010,colors.shine);draw(x*1.72,.37+bob,.667,.10,.045,.02,colors.blush);draw(x,.91+bob,.67,.16,.035,.035,colors.hair,0,0,x<0?.12:-.12);}
        draw(0,.40+bob,.704,.035,.07,.035,colors.skin);draw(0,.25+bob,.705,.09,.025,.02,colors.mouth);
        // Small front hair highlights and a gently moving sleeve/hand.
        draw(-.35,1.48+bob,.48,.30,.055,.035,colors.cyan,0,0,-.18);draw(.43,-.80+bob,.42,.20,.27,.18,colors.skin,0,0,.18+Math.sin(now*.0018)*.08);
        requestAnimationFrame(render);
      };requestAnimationFrame(render);canvas.addEventListener('webglcontextlost',e=>{e.preventDefault();running=false;$('companion-fallback').style.display='block';});
    };
    const toggleAiPanel=()=>{$('ai-panel').classList.toggle('open');if($('ai-panel').classList.contains('open'))$('ai-input').focus();};
    window.__eblanSetDefaultBrowserStatus = message => setStatus(message);
    window.__eblanSetClearDataStatus = message => setStatus(message);
    const themeColors = {
      midnight:{bar:'rgba(15,20,34,.98)',sub:'rgba(20,27,44,.98)',field:'#0c1323',btn:'#202a40',hover:'#31405f',fg:'#eef2ff',muted:'#9aa9c5',line:'rgba(148,163,184,.22)'},
      light:{bar:'rgba(244,247,252,.98)',sub:'rgba(232,238,248,.98)',field:'#fff',btn:'#e4eaf5',hover:'#d5deed',fg:'#182238',muted:'#68758f',line:'rgba(52,67,98,.2)'},
      forest:{bar:'rgba(9,30,25,.98)',sub:'rgba(15,45,36,.98)',field:'#0b241e',btn:'#173d31',hover:'#245544',fg:'#e7fff3',muted:'#a9cdbb',line:'rgba(145,203,174,.22)'},
      ocean:{bar:'rgba(7,25,42,.98)',sub:'rgba(14,47,70,.98)',field:'#081e32',btn:'#173a55',hover:'#20516f',fg:'#e6f5ff',muted:'#a6c8df',line:'rgba(126,185,220,.22)'},
      rose:{bar:'rgba(36,17,31,.98)',sub:'rgba(66,30,54,.98)',field:'#281322',btn:'#4b2940',hover:'#633653',fg:'#fff0fa',muted:'#d5aabe',line:'rgba(225,160,197,.22)'}
    };
    const applySettings = settings => {
      const s={...browserData.settings,...(settings||{})}; const c=themeColors[s.theme]||themeColors.midnight;
      const accent=s.accent_color||'#a78bfa';Object.entries({'--bar-bg':c.bar,'--sub-bg':c.sub,'--field':c.field,'--btn':c.btn,'--btn-hover':c.hover,'--fg':c.fg,'--muted':c.muted,'--line':c.line,'--accent':accent,'--accent2':'#83e6cf','--active':`color-mix(in srgb, ${accent} 25%, transparent)`}).forEach(([k,v])=>host.style.setProperty(k,v));
      $('tabsbar').classList.toggle('compact',!!s.compact_tabs);$('pinsbar').style.display=s.show_pinned_bar===false?'none':'';$('companion').classList.toggle('hidden',s.show_companion===false);$('zoom-label').textContent=Math.round((s.zoom_level||1)*100)+'%';
      if(document.documentElement.dataset.eblanHome==='true'&&window.__eblanHomeSetData)window.__eblanHomeSetData({settings:s});
    };
    const renderPins = () => {
      const items=$('pins-items');items.replaceChildren();const pins=browserData.pinned_pages||[];
      const showPins=pins.length>0&&browserData.settings.show_pinned_bar!==false;
      $('pinsbar').classList.toggle('visible',showPins);
      const chromeHeight=(browserData.settings.compact_tabs?34:39)+57+(showPins?29:0);if(chromeLayoutReady&&document.body){if(!document.body.hasAttribute('data-eblan-original-padding-top'))document.body.setAttribute('data-eblan-original-padding-top',getComputedStyle(document.body).paddingTop||'0px');const original=document.body.getAttribute('data-eblan-original-padding-top')||'0px';document.body.style.setProperty('padding-top',`calc(${original} + ${chromeHeight}px)`,'important');document.documentElement.style.setProperty('scroll-padding-top',chromeHeight+'px','important');}
      pins.forEach(pin=>{const item=document.createElement('div');item.className='pin-item';const open=document.createElement('button');open.className='pin-open';open.type='button';open.title=pin.url;open.textContent=pin.title||pin.url;open.addEventListener('click',()=>post({type:'navigate',url:pin.url}));const remove=document.createElement('button');remove.className='pin-remove';remove.type='button';remove.textContent='×';remove.title='Убрать из закреплённых';remove.addEventListener('click',()=>post({type:'remove_pin',url:pin.url}));item.append(open,remove);items.append(item);});
      const isHome=document.documentElement.dataset.eblanHome==='true';const current=!isHome&&pins.some(pin=>pin.url===location.href);$('pin').disabled=isHome;$('pin').textContent=current?'★':'☆';$('pin').classList.toggle('active',current);
    };
    const renderTabs = () => {
      const root=$('tabs-list');root.replaceChildren();
      (browserData.tabs||[]).forEach(tab=>{const item=document.createElement('div');item.className='tab'+(tab.id===browserData.active_tab_id?' active':'');item.draggable=true;item.dataset.tabId=String(tab.id);item.addEventListener('dragstart',e=>{e.dataTransfer.setData('text/plain',String(tab.id));e.dataTransfer.effectAllowed='move';});item.addEventListener('dragover',e=>{e.preventDefault();e.dataTransfer.dropEffect='move';item.classList.add('drag-target');});item.addEventListener('dragleave',()=>item.classList.remove('drag-target'));item.addEventListener('drop',e=>{e.preventDefault();item.classList.remove('drag-target');const from=Number(e.dataTransfer.getData('text/plain'));if(Number.isInteger(from)&&from!==tab.id)post({type:'reorder_tabs',from,to:tab.id});});const favicon=document.createElement('span');favicon.className='tab-favicon';if(tab.is_loading){const spinner=document.createElement('span');spinner.className='tab-spinner';favicon.append(spinner);}else if(tab.favicon&&/^https?:\/\//i.test(tab.favicon)){const img=document.createElement('img');img.src=tab.favicon;img.alt='';img.referrerPolicy='no-referrer';img.onerror=()=>{favicon.textContent='🌐';};favicon.append(img);}else{favicon.textContent='🌐';}const select=document.createElement('button');select.className='tab-label';select.type='button';select.title=tab.url||tab.title;select.textContent=tab.title||'Новая вкладка';select.addEventListener('click',()=>post({type:'switch_tab',id:tab.id}));const close=document.createElement('button');close.className='tab-close';close.type='button';close.title='Закрыть вкладку';close.textContent='×';close.addEventListener('click',e=>{e.stopPropagation();post({type:'close_tab',id:tab.id});});item.append(favicon,select,close);root.append(item);if(tab.id===browserData.active_tab_id&&lastActiveTabId!==tab.id){item.scrollIntoView({block:'nearest',inline:'nearest'});lastActiveTabId=tab.id;}});
      const add=document.createElement('button');add.className='tab-add';add.id='new-tab';add.type='button';add.title='Новая вкладка (Ctrl+T)';add.setAttribute('aria-label','Новая вкладка');add.textContent='＋';add.addEventListener('click',()=>post({type:'new_tab'}));root.append(add);const last=(browserData.tabs||[])[(browserData.tabs||[]).length-1];if(last&&last.id===browserData.active_tab_id)root.scrollLeft=root.scrollWidth;
    };
    const formatBytes = n => {if(!Number.isFinite(n)||n<=0)return '0 Б';const units=['Б','КБ','МБ','ГБ'];let i=0,v=n;while(v>=1024&&i<units.length-1){v/=1024;i++;}return `${v.toFixed(i?1:0)} ${units[i]}`;};
    const renderDownloads = () => {
      const root=$('downloads-list');root.replaceChildren();const items=browserData.downloads||[];const hasActive=items.some(d=>d.status==='Загружается');$('downloads-badge').classList.toggle('active',hasActive);$('downloads-button').title=hasActive?'Есть активные загрузки':'Загрузки';
      if(!items.length){const empty=document.createElement('div');empty.className='download-empty';empty.textContent='Загрузок пока нет.';root.append(empty);return;}
      [...items].reverse().forEach(d=>{const row=document.createElement('article');row.className='download-row';const top=document.createElement('div');top.className='download-top';const name=document.createElement('div');name.className='download-name';name.textContent=d.file_name||'Файл';name.title=d.path||d.url;const state=document.createElement('div');state.className='download-state';state.textContent=d.status||'Загружается';top.append(name,state);const meta=document.createElement('div');meta.className='download-meta';meta.textContent=`${formatBytes(d.bytes_received||0)} получено · ${d.url||''}`;const track=document.createElement('div');track.className='progress-track';const fill=document.createElement('div');fill.className='progress-fill';if(d.status==='Загружается'){fill.classList.add('indeterminate');}else if(d.status==='Ошибка'||d.status==='Прервано'){fill.style.background='#d45b72';fill.style.width='100%';}else{fill.style.width='100%';}track.append(fill);row.append(top,meta,track);if(d.status==='Завершено'&&d.path){const actions=document.createElement('div');actions.className='download-actions';const open=document.createElement('button');open.type='button';open.textContent='Открыть файл';open.addEventListener('click',()=>post({type:'open_download',id:d.id}));actions.append(open);row.append(actions);}root.append(row);});
    };
    const showDownloads = () => { $('menu-panel').classList.remove('open');$('find-panel').classList.remove('open');$('downloads-panel').classList.add('open');renderDownloads(); };
    const hideDownloads = () => $('downloads-panel').classList.remove('open');
    const changeZoom = value => {const zoom=Math.min(2,Math.max(.5,Math.round(value*100)/100));browserData.settings.zoom_level=zoom;$('zoom-label').textContent=Math.round(zoom*100)+'%';$('setting-zoom').value=String(zoom);post({type:'set_zoom',zoom});};
    const openFind = () => {$('menu-panel').classList.remove('open');hideDownloads();$('find-panel').classList.add('open');$('find-query').focus();$('find-query').select();};
    const findInPage = backwards => {const q=$('find-query').value;if(!q){$('find-status').textContent='';return;}const found=window.find(q,false,!!backwards,true,false,false);$('find-status').textContent=found?'Найдено':'Нет совпадений';};
    const setSettingsPage = name => {shadow.querySelectorAll('.nav-item').forEach(b=>b.classList.toggle('active',b.dataset.page===name));shadow.querySelectorAll('.settings-page').forEach(p=>p.classList.toggle('active',p.dataset.section===name));const titles={general:'Основные',appearance:'Внешний вид',downloads:'Загрузки',privacy:'Конфиденциальность',vpn:'VPN и Happ',ai:'Нейросеть',about:'О программе'};$('settings-title').textContent=titles[name]||'Настройки';};
    const openSettings = (page='general') => {const s=browserData.settings;$('setting-theme').value=s.theme||'midnight';$('setting-accent').value=s.accent_color||'#a78bfa';$('setting-search').value=s.search_engine||'yandex';$('setting-zoom').value=String(s.zoom_level||1);$('setting-compact').checked=!!s.compact_tabs;$('setting-pins').checked=s.show_pinned_bar!==false;$('setting-companion').checked=s.show_companion!==false;$('setting-newtab').value=s.new_tab||'home';$('setting-home-background').value=s.home_background||'aurora';$('setting-home-background-image').value=s.home_background_image||'';$('setting-ai-endpoint').value=s.ai_endpoint||'http://localhost:11434/v1';$('setting-ai-model').value=s.ai_model||'qwen2.5:7b';$('setting-ai-key').value='';$('setting-ai-clear').checked=false;$('ai-key-note').textContent=s.ai_key_configured?'API key уже сохранён. Оставь поле пустым, чтобы не менять его.':'Необязательно для локальной Ollama. Ключ хранится в локальном settings.json профиля браузера без шифрования; не используй на общем компьютере.';$('downloads-location').textContent=browserData.downloads_dir||'Папка «Загрузки» пользователя Windows';setStatus('');setSettingsPage(page);$('menu-panel').classList.remove('open');hideDownloads();$('find-panel').classList.remove('open');$('settings-overlay').classList.add('open');};
    const closeSettings=()=>{$('settings-overlay').classList.remove('open');};
    const navigate = () => {
      const raw=address.value.trim();
      if(!raw)return;
      if(raw.toLowerCase()==='eblanbrowser://home'||raw.toLowerCase()==='home'){address.blur();post({type:'home'});return;}
      if(/^(mailto|tel|sms|happ|vless|vmess|trojan|ss|socks|socks5|hysteria2|hy2|magnet):/i.test(raw)){address.blur();post({type:'open_external',url:raw});return;}
      let target=raw;
      if(!/^https?:\/\//i.test(raw)){
        if(/^(localhost|127\.0\.0\.1)(:\d+)?(\/.*)?$/i.test(raw)||/^[\w.-]+\.[a-z]{2,}(?::\d+)?(?:\/.*)?$/i.test(raw))target='https://'+raw;
        else{const engines={yandex:'https://yandex.ru/search/?text=',google:'https://www.google.com/search?q=',duckduckgo:'https://duckduckgo.com/?q='};target=(engines[browserData.settings.search_engine]||engines.yandex)+encodeURIComponent(raw);}
      }
      try{const parsed=new URL(target);if(!['http:','https:'].includes(parsed.protocol))throw new Error('Unsupported URL scheme');target=parsed.href;}
      catch(_){$('address').setCustomValidity('Введи адрес сайта или поисковый запрос.');$('address').reportValidity();return;}
      address.value=target;address.blur();
      if(!post({type:'navigate',url:target})){location.assign(target);}
    };
    const getFavicon = () => {const node=document.querySelector('link[rel~="icon"],link[rel="shortcut icon"]');if(!node)return '';try{const icon=new URL(node.href,location.href);return /^https?:$/.test(icon.protocol)?icon.href:'';}catch(_){return '';}};
    const syncAddress = () => {const isHome=document.documentElement.dataset.eblanHome==='true';if(shadow.activeElement!==address)address.value=isHome?'':location.href;renderPins();post({type:'tab_info',title:document.title||(isHome?'Новая вкладка':location.hostname),url:isHome?'eblanbrowser://home':location.href,favicon:isHome?'':getFavicon()});};
    window.__eblanSetBrowserData = data => {if(!data)return;browserData={...browserData,...data};browserData.settings={...browserData.settings,...(data.settings||{})};if(document.documentElement.dataset.eblanHome==='true'&&window.__eblanHomeSetData)window.__eblanHomeSetData({settings:browserData.settings});applySettings(browserData.settings);renderPins();renderTabs();renderDownloads();};
    $('back').addEventListener('click',()=>post({type:'back'}));$('forward').addEventListener('click',()=>post({type:'forward'}));$('reload').addEventListener('click',()=>post({type:'reload'}));$('home').addEventListener('click',()=>post({type:'home'}));$('pin').addEventListener('click',()=>{if(/^https?:\/\//i.test(location.href))post({type:'toggle_pin',url:location.href,title:document.title||location.href});});
    $('downloads-button').addEventListener('click',showDownloads);$('vpn-button').addEventListener('click',()=>openSettings('vpn'));$('close-downloads').addEventListener('click',hideDownloads);$('open-download-folder').addEventListener('click',()=>post({type:'open_downloads_folder'}));$('clear-downloads').addEventListener('click',()=>post({type:'clear_downloads'}));
    $('menu-button').addEventListener('click',()=>{hideDownloads();$('find-panel').classList.remove('open');$('menu-panel').classList.toggle('open');});$('menu-newtab').addEventListener('click',()=>post({type:'new_tab'}));$('zoom-out').addEventListener('click',()=>changeZoom((browserData.settings.zoom_level||1)-.1));$('zoom-in').addEventListener('click',()=>changeZoom((browserData.settings.zoom_level||1)+.1));$('zoom-reset').addEventListener('click',()=>changeZoom(1));$('menu-downloads').addEventListener('click',showDownloads);$('menu-find').addEventListener('click',openFind);$('menu-print').addEventListener('click',()=>{post({type:'print'});$('menu-panel').classList.remove('open');});$('menu-clear-data').addEventListener('click',()=>{if(confirm('Удалить cookies и кэш сайтов?'))post({type:'clear_browsing_data'});$('menu-panel').classList.remove('open');});$('menu-settings').addEventListener('click',()=>openSettings('general'));$('menu-vpn').addEventListener('click',()=>openSettings('vpn'));$('menu-home').addEventListener('click',()=>{ $('menu-panel').classList.remove('open');post({type:'home'});});
    $('close-settings').addEventListener('click',closeSettings);$('cancel-settings').addEventListener('click',closeSettings);$('find-close').addEventListener('click',()=>{$('find-panel').classList.remove('open');});$('find-next').addEventListener('click',()=>findInPage(false));$('find-prev').addEventListener('click',()=>findInPage(true));$('find-query').addEventListener('input',()=>findInPage(false));$('find-query').addEventListener('keydown',e=>{if(e.key==='Enter'){e.preventDefault();findInPage(e.shiftKey);}else if(e.key==='Escape')$('find-panel').classList.remove('open');});$('settings-overlay').addEventListener('click',e=>{if(e.target===$('settings-overlay'))closeSettings();});
    shadow.querySelectorAll('.nav-item').forEach(button=>button.addEventListener('click',()=>setSettingsPage(button.dataset.page)));
    $('save-settings').addEventListener('click',()=>{const settings={theme:$('setting-theme').value,accent_color:$('setting-accent').value,search_engine:$('setting-search').value,zoom_level:parseFloat($('setting-zoom').value)||1,compact_tabs:$('setting-compact').checked,show_pinned_bar:$('setting-pins').checked,show_companion:$('setting-companion').checked,new_tab:$('setting-newtab').value,home_background:$('setting-home-background').value,home_background_image:$('setting-home-background-image').value.trim(),ai_endpoint:$('setting-ai-endpoint').value.trim(),ai_model:$('setting-ai-model').value.trim()};const key=$('setting-ai-key').value.trim();if(key)settings.ai_api_key=key;const clearAiKey=$('setting-ai-clear').checked;post({type:'save_settings',settings,clear_ai_key:clearAiKey});post({type:'set_zoom',zoom:settings.zoom_level});const publicSettings={...settings};delete publicSettings.ai_api_key;browserData.settings={...browserData.settings,...publicSettings,ai_key_configured:clearAiKey?false:(!!key||browserData.settings.ai_key_configured)};applySettings(browserData.settings);$('setting-ai-key').value='';$('setting-ai-clear').checked=false;setStatus('Настройки сохранены.');});
    $('reset-settings').addEventListener('click',()=>{$('setting-theme').value='midnight';$('setting-accent').value='#a78bfa';$('setting-search').value='yandex';$('setting-zoom').value='1';$('setting-compact').checked=false;$('setting-pins').checked=true;$('setting-companion').checked=true;$('setting-newtab').value='home';$('setting-home-background').value='aurora';$('setting-home-background-image').value='';$('setting-ai-endpoint').value='http://localhost:11434/v1';$('setting-ai-model').value='qwen2.5:7b';$('setting-ai-key').value='';$('setting-ai-clear').checked=false;setStatus('Настройки сброшены в форме. Нажми «Сохранить».');});
    $('default-browser').addEventListener('click',()=>{setStatus('Открываю системные настройки Windows…');post({type:'set_default_browser'});});$('clear-data').addEventListener('click',()=>{if(confirm('Удалить cookies и кэш сайтов?')){setStatus('Очищаю данные сайтов…');post({type:'clear_browsing_data'});}});
    $('open-folder-settings').addEventListener('click',()=>post({type:'open_downloads_folder'}));$('show-downloads-settings').addEventListener('click',showDownloads);$('happ-import').addEventListener('click',()=>{const subscription=$('happ-link').value.trim();if(!subscription){setStatus('Сначала вставь ссылку подписки или профиль.');return;}post({type:'happ_import',subscription});setStatus('Передаю ссылку в Happ…');});$('happ-site').addEventListener('click',()=>post({type:'open_happ_site'}));
    $('companion-hide').addEventListener('click',()=>{const s={...browserData.settings,show_companion:false};browserData.settings=s;applySettings(s);post({type:'save_settings',settings:s});});$('companion-avatar').addEventListener('click',toggleAiPanel);$('ai-close').addEventListener('click',()=> $('ai-panel').classList.remove('open'));$('ai-form').addEventListener('submit',e=>{e.preventDefault();const text=$('ai-input').value.trim();if(!text||$('ai-send').disabled)return;aiHistory.push({role:'user',content:text});addAiMessage('user',text);$('ai-input').value='';$('ai-send').disabled=true;$('ai-status').textContent='Помощница думает…';const ok=post({type:'ai_chat',messages:aiHistory.slice(-16)});if(!ok){$('ai-send').disabled=false;$('ai-status').textContent='IPC недоступен. Перезапусти браузер.';}});$('ai-input').addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();$('ai-form').requestSubmit();}});
    $('menu-panel').addEventListener('click',e=>e.stopPropagation());$('address-form').addEventListener('submit',e=>{e.preventDefault();navigate();});address.addEventListener('input',()=>address.setCustomValidity(''));address.addEventListener('focus',()=>address.select());
    window.addEventListener('pointerdown',e=>{if(!host.contains(e.target))$('menu-panel').classList.remove('open');});
    window.addEventListener('keydown',e=>{if(e.altKey&&e.key===','){e.preventDefault();openSettings();}else if(e.ctrlKey&&e.key.toLowerCase()==='f'){e.preventDefault();openFind();}else if(e.ctrlKey&&e.key.toLowerCase()==='p'){e.preventDefault();post({type:'print'});}else if(e.ctrlKey&&(e.key==='+'||e.key==='=')){e.preventDefault();changeZoom((browserData.settings.zoom_level||1)+.1);}else if(e.ctrlKey&&e.key==='-'){e.preventDefault();changeZoom((browserData.settings.zoom_level||1)-.1);}else if(e.ctrlKey&&e.key==='0'){e.preventDefault();changeZoom(1);}else if(e.ctrlKey&&e.key.toLowerCase()==='l'){e.preventDefault();address.focus();address.select();}else if(e.ctrlKey&&e.key.toLowerCase()==='r'){e.preventDefault();post({type:'reload'});}else if(e.ctrlKey&&e.key.toLowerCase()==='d'){e.preventDefault();$('pin').click();}else if(e.ctrlKey&&e.key.toLowerCase()==='j'){e.preventDefault();showDownloads();}else if(e.ctrlKey&&e.key.toLowerCase()==='t'){e.preventDefault();post({type:'new_tab'});}else if(e.ctrlKey&&e.key.toLowerCase()==='w'){e.preventDefault();post({type:'close_tab',id:TAB_ID});}else if(e.ctrlKey&&e.key==='Tab'){e.preventDefault();const tabs=browserData.tabs||[];if(tabs.length>1){const i=tabs.findIndex(t=>t.id===TAB_ID);const next=tabs[(i+(e.shiftKey?tabs.length-1:1))%tabs.length];if(next)post({type:'switch_tab',id:next.id});}}else if(e.altKey&&e.key==='ArrowLeft'){e.preventDefault();post({type:'back'});}else if(e.altKey&&e.key==='ArrowRight'){e.preventDefault();post({type:'forward'});}},true);
    initCompanion3D();syncAddress();post({type:'get_browser_data'});if(!chromeLayoutReady)document.addEventListener('DOMContentLoaded',()=>{chromeLayoutReady=true;renderPins();},{once:true});window.addEventListener('pageshow',syncAddress);window.addEventListener('hashchange',syncAddress);window.addEventListener('popstate',syncAddress);
    const titleObserver=new MutationObserver(syncAddress);const titleRoot=document.head||document.documentElement;if(titleRoot)titleObserver.observe(titleRoot,{childList:true,subtree:true,characterData:true});
    const originalPushState=history.pushState.bind(history),originalReplaceState=history.replaceState.bind(history);history.pushState=function(){const result=originalPushState.apply(history,arguments);setTimeout(syncAddress,0);return result;};history.replaceState=function(){const result=originalReplaceState.apply(history,arguments);setTimeout(syncAddress,0);return result;};
  };
  if(document.documentElement)install();else document.addEventListener('DOMContentLoaded',install,{once:true});
})();
"###;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PinnedPage { url: String, title: String }

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DownloadInfo {
    id: u64,
    url: String,
    file_name: String,
    path: String,
    bytes_received: u64,
    status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct BrowserSettings {
    theme: String,
    accent_color: String,
    search_engine: String,
    zoom_level: f64,
    compact_tabs: bool,
    show_pinned_bar: bool,
    show_companion: bool,
    new_tab: String,
    home_background: String,
    home_background_image: String,
    ai_endpoint: String,
    ai_model: String,
    ai_api_key: String,
}
impl Default for BrowserSettings {
    fn default() -> Self { Self { theme:"midnight".into(), accent_color:"#a78bfa".into(), search_engine:"yandex".into(), zoom_level:1.0, compact_tabs:false, show_pinned_bar:true, show_companion:true, new_tab:"home".into(), home_background:"aurora".into(), home_background_image:String::new(), ai_endpoint:"http://localhost:11434/v1".into(), ai_model:"qwen2.5:7b".into(), ai_api_key:String::new() } }
}
impl BrowserSettings {
    fn sanitized(mut self) -> Self {
        if !["midnight","light","forest","ocean","rose"].contains(&self.theme.as_str()) { self.theme="midnight".into(); }
        if !["yandex","google","duckduckgo"].contains(&self.search_engine.as_str()) { self.search_engine="yandex".into(); }
        if !["home","yandex"].contains(&self.new_tab.as_str()) { self.new_tab="home".into(); }
        if !["aurora","graphite","forest","ocean","sunset"].contains(&self.home_background.as_str()) { self.home_background="aurora".into(); }
        if self.home_background_image.len()>2048 || (!self.home_background_image.is_empty() && !self.home_background_image.starts_with("https://")) { self.home_background_image.clear(); }
        if self.ai_endpoint.len()>2048 || !(self.ai_endpoint.starts_with("http://") || self.ai_endpoint.starts_with("https://")) { self.ai_endpoint="http://localhost:11434/v1".into(); }
        if self.ai_model.trim().is_empty() || self.ai_model.len()>120 { self.ai_model="qwen2.5:7b".into(); }
        if self.ai_api_key.len()>4096 { self.ai_api_key.clear(); }
        if !self.zoom_level.is_finite() || !(0.5..=2.0).contains(&self.zoom_level) { self.zoom_level=1.0; }
        self.zoom_level=(self.zoom_level*100.0).round()/100.0;
        if !(self.accent_color.len()==7 && self.accent_color.starts_with('#') && self.accent_color[1..].chars().all(|c| c.is_ascii_hexdigit())) { self.accent_color="#a78bfa".into(); }
        self
    }
}

#[derive(Serialize)]
struct TabInfo { id: u64, title: String, url: String, favicon: Option<String>, is_loading: bool }

#[derive(Clone, Debug, Deserialize)]
struct AiChatMessage { role: String, content: String }

#[derive(Debug, Deserialize)]
#[serde(tag="type", rename_all="snake_case")]
enum IpcMessage {
    GetBrowserData,
    TabInfo { tab_id: Option<u64>, title: String, url: String, #[serde(default)] favicon: Option<String> },
    TogglePin { url: String, title: String },
    RemovePin { url: String },
    SaveSettings { settings: BrowserSettings, #[serde(default)] clear_ai_key: bool },
    AiChat { messages: Vec<AiChatMessage> },
    Home,
    Navigate { url: String },
    Back,
    Forward,
    Reload,
    NewTab,
    SwitchTab { id: u64 },
    ReorderTabs { from: u64, to: u64 },
    CloseTab { id: u64 },
    SetDefaultBrowser,
    ClearBrowsingData,
    OpenDownload { id: u64 },
    OpenDownloadsFolder,
    ClearDownloads,
    HappImport { subscription: String },
    OpenHappSite,
    OpenExternal { url: String },
    Print,
    SetZoom { zoom: f64 },
}

#[derive(Debug)]
enum UserEvent {
    RefreshBrowserData,
    DownloadProgress { id: u64, bytes_received: u64 },
    NavigateHome(u64),
    Navigate(u64, String),
    Back(u64),
    Forward(u64),
    Reload(u64),
    NewTab,
    NewTabWithUrl(String),
    SwitchTab(u64),
    ReorderTabs { from: u64, to: u64 },
    CloseTab(u64),
    UpdateTabInfo { id: u64, title: String, url: String, favicon: Option<String> },
    PageLoading { id: u64, is_loading: bool },
    SetDefaultBrowser,
    ClearBrowsingData,
    OpenDownload(u64),
    OpenDownloadsFolder,
    ClearDownloads,
    HappImport(String),
    OpenHappSite,
    OpenExternal(String),
    Print(u64),
    SetZoom(f64),
    AiResponse { id: u64, reply: String },
}

#[derive(Clone, Default)]
struct DownloadStore {
    items: Arc<Mutex<Vec<DownloadInfo>>>,
    active: Arc<Mutex<std::collections::HashMap<u64, Arc<std::sync::atomic::AtomicBool>>>>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
}

#[derive(Clone)]
struct SharedData {
    pinned_pages: Arc<Mutex<Vec<PinnedPage>>>,
    settings: Arc<Mutex<BrowserSettings>>,
    downloads: DownloadStore,
}

struct BrowserTab { id: u64, webview: wry::WebView, title: String, url: String, favicon: Option<String>, is_loading: bool, ipc_token: String }

fn app_data_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os="windows") {
        env::var_os("APPDATA").map(PathBuf::from).or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Roaming")))?
    } else if cfg!(target_os="macos") {
        env::var_os("HOME").map(PathBuf::from).map(|p| p.join("Library").join("Application Support"))?
    } else {
        env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local").join("share")))?
    };
    Some(base.join("EblanBrowser"))
}
fn data_file(name: &str) -> Option<PathBuf> { Some(app_data_dir()?.join(name)) }
fn load_json<T: for<'de> Deserialize<'de> + Default>(name: &str) -> T {
    data_file(name).and_then(|p|fs::read_to_string(p).ok()).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default()
}
fn save_json<T: Serialize>(name: &str, value: &T) {
    let Some(path)=data_file(name) else { eprintln!("Не удалось определить папку данных EblanBrowser"); return; };
    let Some(parent)=path.parent() else { return; };
    if let Err(e)=fs::create_dir_all(parent) { eprintln!("Не удалось создать папку данных: {e}"); return; }
    match serde_json::to_vec_pretty(value) { Ok(bytes)=>if let Err(e)=fs::write(path,bytes){eprintln!("Не удалось сохранить данные: {e}");},Err(e)=>eprintln!("Не удалось сериализовать данные: {e}") }
}
fn load_pinned_pages() -> Vec<PinnedPage> {
    let mut pins: Vec<PinnedPage> = load_json("pinned_pages.json");
    pins.retain(|p|is_web_url(&p.url)); pins.truncate(80); pins
}
fn is_web_url(url: &str) -> bool {
    let u=url.trim();
    let lower=u.to_ascii_lowercase();
    u.len()<=4096 && !u.chars().any(char::is_whitespace) && (lower.starts_with("https://")||lower.starts_with("http://"))
}
fn safe_json<T: Serialize>(value: &T) -> String { serde_json::to_string(value).unwrap_or_else(|_|"null".into()) }

fn toolbar_script(tab_id: u64, ipc_token: &str) -> String {
    use base64::Engine as _;
    let companion = base64::engine::general_purpose::STANDARD.encode(include_bytes!("../assets/companion-sprite.png"));
    BROWSER_TOOLBAR_TEMPLATE
        .replace("__EBLAN_TAB_ID__", &tab_id.to_string())
        .replace("__EBLAN_IPC_TOKEN__", ipc_token)
        .replace("__EBLAN_COMPANION_DATA__", &format!("data:image/png;base64,{companion}"))
}
/// Save the built-in start page as a real local document and return a properly
/// escaped file:// URL. WebView2's NavigateToString path can fail silently on
/// some Windows builds while normal HTTPS navigation still works. Loading a
/// trusted file URL uses the same navigation path as ordinary sites.
fn home_page_url() -> Result<String, String> {
    let directory = app_data_dir().ok_or_else(|| "Не удалось определить папку данных EblanBrowser".to_string())?;
    fs::create_dir_all(&directory).map_err(|e| format!("Не удалось создать папку домашней страницы: {e}"))?;
    let path = directory.join("home.html");
    fs::write(&path, HOME_PAGE.as_bytes()).map_err(|e| format!("Не удалось сохранить домашнюю страницу: {e}"))?;
    Url::from_file_path(&path)
        .map(|url| url.to_string())
        .map_err(|_| format!("Не удалось преобразовать путь домашней страницы в URL: {}", path.display()))
}

fn is_home_page_url(candidate: &str, expected: &str) -> bool {
    Url::parse(candidate).ok().zip(Url::parse(expected).ok())
        .is_some_and(|(candidate, expected)| candidate == expected)
}
fn make_ipc_token(tab_id: u64) -> String {
    let nanos=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_nanos()).unwrap_or_default();
    format!("{:032x}-{:08x}-{:016x}",nanos,std::process::id(),tab_id)
}

fn downloads_dir() -> PathBuf {
    #[cfg(target_os="windows")]
    {
        if let Some(profile) = env::var_os("USERPROFILE") { return PathBuf::from(profile).join("Downloads"); }
    }
    #[cfg(target_os="macos")]
    {
        if let Some(home) = env::var_os("HOME") { return PathBuf::from(home).join("Downloads"); }
    }
    #[cfg(target_os="linux")]
    {
        if let Some(home) = env::var_os("HOME") { return PathBuf::from(home).join("Downloads"); }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join("Downloads")
}

fn clean_download_name(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let cleaned = cleaned.trim().trim_matches('.').to_string();
    if cleaned.is_empty() { "download.bin".into() } else { cleaned.chars().take(180).collect() }
}

fn unique_download_path(folder: &PathBuf, suggested: Option<&std::ffi::OsStr>) -> PathBuf {
    let name = suggested.and_then(|s| s.to_str()).map(clean_download_name).unwrap_or_else(|| {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default();
        format!("download-{stamp}.bin")
    });
    let original = PathBuf::from(&name);
    let stem = original.file_stem().and_then(|v| v.to_str()).unwrap_or("download");
    let ext = original.extension().and_then(|v| v.to_str()).map(|v| format!(".{v}")).unwrap_or_default();
    let first = folder.join(&name);
    if !first.exists() { return first; }
    for index in 1..10000 {
        let candidate = folder.join(format!("{stem} ({index}){ext}"));
        if !candidate.exists() { return candidate; }
    }
    folder.join(format!("{stem}-{}.{}", std::process::id(), "download"))
}

fn open_path(path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os="windows")]
    {
        Command::new("explorer.exe").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(target_os="macos")]
    {
        std::process::Command::new("open").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(target_os="linux")]
    {
        std::process::Command::new("xdg-open").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}

fn open_external(url: &str) -> Result<(), String> {
    #[cfg(target_os="windows")]
    {
        Command::new("explorer.exe").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(target_os="macos")]
    {
        std::process::Command::new("open").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(target_os="linux")]
    {
        std::process::Command::new("xdg-open").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}

fn is_external_app_url(url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else { return false; };
    matches!(scheme.to_ascii_lowercase().as_str(),
        "mailto" | "tel" | "sms" | "happ" | "vless" | "vmess" | "trojan" |
        "ss" | "socks" | "socks5" | "hysteria2" | "hy2" | "magnet")
}

fn happ_import_url(input: &str) -> Result<String, String> {
    let value = input.trim();
    if value.is_empty() || value.len() > 4096 || value.chars().any(char::is_whitespace) {
        return Err("Проверь ссылку: она пустая, слишком длинная или содержит пробелы.".into());
    }
    let lower = value.to_ascii_lowercase();
    if lower.starts_with("happ://crypto") || lower.starts_with("happ://add/") {
        return Ok(value.to_string());
    }
    if ["https://", "http://"].iter().any(|prefix| lower.starts_with(prefix)) {
        return Ok(format!("happ://add/{value}"));
    }
    if ["vless://", "vmess://", "trojan://", "ss://", "socks://", "socks5://", "hysteria2://", "hy2://"].iter().any(|prefix| lower.starts_with(prefix)) {
        return Ok(value.to_string());
    }
    Err("Поддерживаются HTTPS-подписки, happ://crypto и профили VLESS/VMess/Trojan/SS/SOCKS/Hysteria2.".into())
}

fn call_ai_api(settings: &BrowserSettings, messages: Vec<AiChatMessage>) -> Result<String, String> {
    let mut endpoint = settings.ai_endpoint.trim().trim_end_matches('/').to_string();
    if endpoint.is_empty() { return Err("Укажи API endpoint в Настройки → Нейросеть.".into()); }
    let parsed = Url::parse(&endpoint).map_err(|e| format!("Некорректный API endpoint: {e}"))?;
    if !matches!(parsed.scheme(), "http" | "https") { return Err("API endpoint должен начинаться с http:// или https://".into()); }
    if !endpoint.ends_with("/chat/completions") { endpoint.push_str("/chat/completions"); }
    let mut clean_messages = Vec::new();
    clean_messages.push(serde_json::json!({"role":"system","content":"Ты — дружелюбная русскоязычная AI-помощница браузера EblanBrowser. Отвечай полезно, безопасно и по делу. Не утверждай, что можешь управлять браузером, если пользователь явно не просит и такой инструмент не подключён."}));
    for message in messages.into_iter().rev().take(16).collect::<Vec<_>>().into_iter().rev() {
        if !["user", "assistant"].contains(&message.role.as_str()) { continue; }
        let content: String = message.content.chars().take(5000).collect();
        if !content.trim().is_empty() { clean_messages.push(serde_json::json!({"role":message.role,"content":content})); }
    }
    if clean_messages.len() <= 1 { return Err("Напиши сообщение помощнице.".into()); }
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(8))
        .timeout(std::time::Duration::from_secs(90))
        .build().map_err(|e| format!("Не удалось создать HTTP-клиент: {e}"))?;
    let mut request = client.post(&endpoint).json(&serde_json::json!({"model":settings.ai_model,"messages":clean_messages,"stream":false}));
    if !settings.ai_api_key.trim().is_empty() { request = request.bearer_auth(settings.ai_api_key.trim()); }
    let response = request.send().map_err(|e| format!("Не удалось связаться с AI API: {e}. Проверь адрес, интернет и запущена ли Ollama."))?;
    let status = response.status();
    let value: serde_json::Value = response.json().map_err(|e| format!("AI API вернул некорректный JSON: {e}"))?;
    if !status.is_success() {
        let reason = value.pointer("/error/message").and_then(|v|v.as_str()).unwrap_or("проверь модель, endpoint и API key");
        return Err(format!("AI API: HTTP {status} — {reason}"));
    }
    value.pointer("/choices/0/message/content").and_then(|v|v.as_str()).map(|s|s.trim().to_string()).filter(|s|!s.is_empty()).ok_or_else(|| "AI API не вернул текст ответа. Проверь совместимость endpoint.".into())
}

fn persist_downloads(store: &DownloadStore) {
    if let Ok(items) = store.items.lock() { save_json("downloads.json", &*items); }
}

fn load_downloads() -> Vec<DownloadInfo> {
    let mut items: Vec<DownloadInfo> = load_json("downloads.json");
    for item in &mut items { if item.status == "Загружается" { item.status = "Прервано".into(); } }
    items.truncate(100);
    items
}

fn create_webview(
    window: &Window,
    tab_id: u64,
    visible: bool,
    initial_url: Option<&str>,
    ipc_token: String,
    proxy: EventLoopProxy<UserEvent>,
    shared: SharedData,
    web_context: &mut wry::WebContext,
) -> wry::Result<wry::WebView> {
    let logical = window.inner_size().to_logical::<u32>(window.scale_factor());
    let bounds = Rect {
        position: LogicalPosition::new(0.0,0.0).into(),
        size: WryLogicalSize::new(logical.width,logical.height).into(),
    };
    let proxy_for_ipc=proxy.clone();
    let shared_for_ipc=shared.clone();
    let expected_token=ipc_token.clone();
    let ipc_handler=move |request: wry::http::Request<String>| {
        let Ok(mut payload)=serde_json::from_str::<serde_json::Value>(request.body()) else { return; };
        if payload.get("ipc_token").and_then(|v|v.as_str()) != Some(expected_token.as_str()) { return; }
        if let Some(object)=payload.as_object_mut(){object.remove("ipc_token");}
        let Ok(message)=serde_json::from_value::<IpcMessage>(payload) else { return; };
        match message {
            IpcMessage::GetBrowserData => { let _=proxy_for_ipc.send_event(UserEvent::RefreshBrowserData); }
            IpcMessage::TabInfo{tab_id:message_tab,title,url,favicon} => { let safe_favicon=favicon.filter(|u|is_web_url(u)); let _=proxy_for_ipc.send_event(UserEvent::UpdateTabInfo{id:message_tab.unwrap_or(tab_id),title,url,favicon:safe_favicon}); }
            IpcMessage::Home => { let _=proxy_for_ipc.send_event(UserEvent::NavigateHome(tab_id)); }
            IpcMessage::Navigate{url} => { if is_web_url(&url) { let _=proxy_for_ipc.send_event(UserEvent::Navigate(tab_id,url)); } }
            IpcMessage::Back => { let _=proxy_for_ipc.send_event(UserEvent::Back(tab_id)); }
            IpcMessage::Forward => { let _=proxy_for_ipc.send_event(UserEvent::Forward(tab_id)); }
            IpcMessage::Reload => { let _=proxy_for_ipc.send_event(UserEvent::Reload(tab_id)); }
            IpcMessage::NewTab => { let _=proxy_for_ipc.send_event(UserEvent::NewTab); }
            IpcMessage::SwitchTab{id} => { let _=proxy_for_ipc.send_event(UserEvent::SwitchTab(id)); }
            IpcMessage::ReorderTabs{from,to} => { let _=proxy_for_ipc.send_event(UserEvent::ReorderTabs{from,to}); }
            IpcMessage::CloseTab{id} => { let _=proxy_for_ipc.send_event(UserEvent::CloseTab(id)); }
            IpcMessage::SetDefaultBrowser => { let _=proxy_for_ipc.send_event(UserEvent::SetDefaultBrowser); }
            IpcMessage::ClearBrowsingData => { let _=proxy_for_ipc.send_event(UserEvent::ClearBrowsingData); }
            IpcMessage::OpenDownload{id} => { let _=proxy_for_ipc.send_event(UserEvent::OpenDownload(id)); }
            IpcMessage::OpenDownloadsFolder => { let _=proxy_for_ipc.send_event(UserEvent::OpenDownloadsFolder); }
            IpcMessage::ClearDownloads => { let _=proxy_for_ipc.send_event(UserEvent::ClearDownloads); }
            IpcMessage::HappImport{subscription} => { let _=proxy_for_ipc.send_event(UserEvent::HappImport(subscription)); }
            IpcMessage::OpenHappSite => { let _=proxy_for_ipc.send_event(UserEvent::OpenHappSite); }
            IpcMessage::OpenExternal{url} => { if is_external_app_url(&url) { let _=proxy_for_ipc.send_event(UserEvent::OpenExternal(url)); } }
            IpcMessage::Print => { let _=proxy_for_ipc.send_event(UserEvent::Print(tab_id)); }
            IpcMessage::SetZoom{zoom} => { let _=proxy_for_ipc.send_event(UserEvent::SetZoom(zoom)); }
            IpcMessage::TogglePin{url,title} => {
                if is_web_url(&url) { if let Ok(mut pins)=shared_for_ipc.pinned_pages.lock() {
                    if let Some(i)=pins.iter().position(|p|p.url==url){pins.remove(i);}else if pins.len()<80{let t=title.trim().chars().take(120).collect::<String>();pins.push(PinnedPage{url:url.clone(),title:if t.is_empty(){url}else{t}});}
                    save_json("pinned_pages.json",&*pins);
                }} let _=proxy_for_ipc.send_event(UserEvent::RefreshBrowserData);
            }
            IpcMessage::RemovePin{url} => { if let Ok(mut pins)=shared_for_ipc.pinned_pages.lock(){pins.retain(|p|p.url!=url);save_json("pinned_pages.json",&*pins);}let _=proxy_for_ipc.send_event(UserEvent::RefreshBrowserData); }
            IpcMessage::SaveSettings{mut settings,clear_ai_key} => { if let Ok(mut current)=shared_for_ipc.settings.lock(){if settings.ai_api_key.trim().is_empty()&&!clear_ai_key{settings.ai_api_key=current.ai_api_key.clone();}if clear_ai_key{settings.ai_api_key.clear();}let settings=settings.sanitized();*current=settings.clone();save_json("settings.json",&settings);}let _=proxy_for_ipc.send_event(UserEvent::RefreshBrowserData); }
            IpcMessage::AiChat{messages} => { let settings=shared_for_ipc.settings.lock().map(|s|s.clone()).unwrap_or_default();let ai_proxy=proxy_for_ipc.clone();std::thread::spawn(move || {let reply=call_ai_api(&settings,messages).unwrap_or_else(|error|format!("Не удалось получить ответ: {error}"));let _=ai_proxy.send_event(UserEvent::AiResponse{id:tab_id,reply});}); }
        }
    };
    let popup_proxy = proxy.clone();
    let navigation_proxy = proxy.clone();
    let page_load_proxy = proxy.clone();
    let download_started_store = shared.downloads.clone();
    let download_started_proxy = proxy.clone();
    let download_completed_store = shared.downloads.clone();
    let download_completed_proxy = proxy.clone();
    let local_home_url = match home_page_url() {
        Ok(url) => url,
        Err(error) => {
            eprintln!("{error}. Временно открываю Яндекс вместо домашней страницы.");
            "https://yandex.ru/".to_string()
        }
    };
    let allowed_home_url = local_home_url.clone();
    let builder = WebViewBuilder::new_with_web_context(web_context)
        .with_bounds(bounds)
        .with_visible(visible)
        .with_initialization_script_for_main_only(toolbar_script(tab_id,&ipc_token),true)
        .with_ipc_handler(ipc_handler)
        .with_new_window_req_handler(move |url, _features| {
            if is_web_url(&url) {
                let _ = popup_proxy.send_event(UserEvent::NewTabWithUrl(url));
                wry::NewWindowResponse::Deny
            } else if url == "about:blank" {
                // Some sign-in/OAuth flows create a blank popup and navigate it later.
                // Keep the platform popup path for this special case.
                wry::NewWindowResponse::Allow
            } else {
                if is_external_app_url(&url) { let _ = popup_proxy.send_event(UserEvent::OpenExternal(url)); }
                wry::NewWindowResponse::Deny
            }
        })
        .with_navigation_handler(move |url| {
            if is_web_url(&url) || url == "about:blank" || url.starts_with("about:srcdoc") || url.starts_with("blob:") || is_home_page_url(&url, &allowed_home_url) {
                true
            } else {
                if is_external_app_url(&url) { let _ = navigation_proxy.send_event(UserEvent::OpenExternal(url)); }
                false
            }
        })
        // `Default` preserves the platform's native permission flow. Wry 0.58.2
        // has Allow/Deny/Default; there is no PermissionResponse::Prompt variant.
        .with_permission_handler(|_| wry::PermissionResponse::Default)
        .with_clipboard(true)
        .with_back_forward_navigation_gestures(true)
        .with_on_page_load_handler(move |event, _url| {
            let is_loading = matches!(event, wry::PageLoadEvent::Started);
            let _ = page_load_proxy.send_event(UserEvent::PageLoading { id: tab_id, is_loading });
        })
        .with_download_started_handler(move |url, suggested_path| {
            let folder = downloads_dir();
            if fs::create_dir_all(&folder).is_err() { return false; }
            let destination = unique_download_path(&folder, suggested_path.file_name());
            *suggested_path = destination.clone();
            let id = download_started_store.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            let file_name = destination.file_name().and_then(|v| v.to_str()).unwrap_or("download.bin").to_string();
            let entry = DownloadInfo { id, url: url.clone(), file_name, path: destination.to_string_lossy().to_string(), bytes_received: 0, status: "Загружается".into() };
            if let Ok(mut items) = download_started_store.items.lock() { items.push(entry); if items.len() > 100 { let excess = items.len() - 100; items.drain(0..excess); } }
            let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
            if let Ok(mut active) = download_started_store.active.lock() { active.insert(id, stop.clone()); }
            let poll_path = destination.clone();
            let poll_proxy = download_started_proxy.clone();
            std::thread::spawn(move || {
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    let bytes = fs::metadata(&poll_path).map(|m| m.len()).unwrap_or(0);
                    let _ = poll_proxy.send_event(UserEvent::DownloadProgress { id, bytes_received: bytes });
                    std::thread::sleep(std::time::Duration::from_millis(450));
                }
            });
            persist_downloads(&download_started_store);
            let _ = download_started_proxy.send_event(UserEvent::RefreshBrowserData);
            true
        })
        .with_download_completed_handler(move |url, saved_path, success| {
            let mut completed_id = None;
            if let Ok(mut items) = download_completed_store.items.lock() {
                let completed_path = saved_path.as_ref().map(|path| path.to_string_lossy().to_string());
                if let Some(item) = items.iter_mut().rev().find(|item| {
                    item.status == "Загружается" &&
                    (completed_path.as_ref().is_some_and(|path| path == &item.path) || item.url == url)
                }) {
                    completed_id = Some(item.id);
                    if let Some(path) = saved_path.as_ref() { item.path = path.to_string_lossy().to_string(); item.file_name = path.file_name().and_then(|v| v.to_str()).unwrap_or(&item.file_name).to_string(); }
                    item.bytes_received = fs::metadata(&item.path).map(|m| m.len()).unwrap_or(item.bytes_received);
                    item.status = if success { "Завершено".into() } else { "Ошибка".into() };
                }
            }
            if let Some(id) = completed_id {
                if let Ok(mut active) = download_completed_store.active.lock() { if let Some(stop) = active.remove(&id) { stop.store(true, std::sync::atomic::Ordering::Relaxed); } }
            }
            persist_downloads(&download_completed_store);
            let _ = download_completed_proxy.send_event(UserEvent::RefreshBrowserData);
        });
    let builder=if let Some(url)=initial_url { builder.with_url(url) } else { builder.with_url(local_home_url) };
    builder.build_as_child(window)
}

fn app_icon() -> Option<winit::window::Icon> {
    let decoded=image::load_from_memory(include_bytes!("../assets/eblanbrowser-icon.png")).ok()?.into_rgba8();
    let (width,height)=decoded.dimensions();winit::window::Icon::from_rgba(decoded.into_raw(),width,height).ok()
}

struct BrowserApp {
    window: Option<Window>,
    tabs: Vec<BrowserTab>,
    web_context: Option<wry::WebContext>,
    active_tab_id: u64,
    next_tab_id: u64,
    shared: SharedData,
    event_proxy: EventLoopProxy<UserEvent>,
}
impl BrowserApp {
    fn broadcast_browser_data(&self) {
        if let (Some(window),Some(active))=(self.window.as_ref(),self.tabs.iter().find(|t|t.id==self.active_tab_id)) {
            window.set_title(&format!("{} — EblanBrowser",active.title));
        }
        let pins=self.shared.pinned_pages.lock().map(|v|v.clone()).unwrap_or_default();
        let settings=self.shared.settings.lock().map(|v|v.clone()).unwrap_or_default();
        let public_settings=serde_json::json!({
            "theme":settings.theme,"accent_color":settings.accent_color,"search_engine":settings.search_engine,
            "zoom_level":settings.zoom_level,"compact_tabs":settings.compact_tabs,"show_pinned_bar":settings.show_pinned_bar,
            "show_companion":settings.show_companion,"new_tab":settings.new_tab,
            "home_background":settings.home_background,"home_background_image":settings.home_background_image,
            "ai_endpoint":settings.ai_endpoint,"ai_model":settings.ai_model,"ai_key_configured":!settings.ai_api_key.is_empty()
        });
        let downloads=self.shared.downloads.items.lock().map(|v|v.clone()).unwrap_or_default();
        let tabs:Vec<TabInfo>=self.tabs.iter().map(|t|TabInfo{id:t.id,title:t.title.clone(),url:t.url.clone(),favicon:t.favicon.clone(),is_loading:t.is_loading}).collect();
        let json=safe_json(&serde_json::json!({"pinned_pages":pins,"settings":public_settings,"tabs":tabs,"downloads":downloads,"downloads_dir":downloads_dir().to_string_lossy(),"active_tab_id":self.active_tab_id}));
        let script=format!("if(window.__eblanSetBrowserData)window.__eblanSetBrowserData({json});");
        for tab in &self.tabs { let _=tab.webview.evaluate_script(&script); }
    }
    fn show_tab(&mut self,id:u64) {
        if !self.tabs.iter().any(|t|t.id==id){return;}
        self.active_tab_id=id;
        for tab in &self.tabs { let visible=tab.id==id;let _=tab.webview.set_visible(visible);if visible{let _=tab.webview.focus();} }
        self.broadcast_browser_data();
    }
    fn add_tab(&mut self, initial_url: Option<String>) {
        if self.tabs.len()>=30 { eprintln!("Достигнут лимит в 30 вкладок");return; }
        for tab in &self.tabs { let _=tab.webview.set_visible(false); }
        let id=self.next_tab_id;self.next_tab_id+=1;
        let new_url=initial_url.or_else(||{
            let s=self.shared.settings.lock().ok()?.clone();
            if s.new_tab=="yandex" {Some("https://yandex.ru/".into())} else {None}
        });
        let ipc_token=make_ipc_token(id);
        let creation_result={
            let Some(window)=self.window.as_ref() else{return;};
            let Some(context)=self.web_context.as_mut() else{return;};
            create_webview(window,id,true,new_url.as_deref(),ipc_token.clone(),self.event_proxy.clone(),self.shared.clone(),context)
        };
        match creation_result {
            Ok(webview)=>{let zoom=self.shared.settings.lock().map(|s|s.zoom_level).unwrap_or(1.0);let _=webview.zoom(zoom);let title=new_url.as_deref().map(|u|u.to_string()).unwrap_or_else(||"Новая вкладка".into());let url=new_url.unwrap_or_else(||"eblanbrowser://home".into());self.tabs.push(BrowserTab{id,webview,title,url,favicon:None,is_loading:true,ipc_token});self.active_tab_id=id;self.broadcast_browser_data();}
            Err(error)=>{eprintln!("Не удалось создать вкладку: {error}");if let Some(first)=self.tabs.first().map(|t|t.id){self.show_tab(first);}}
        }
    }
    fn reorder_tabs(&mut self, from: u64, to: u64) {
        let Some(from_index) = self.tabs.iter().position(|tab| tab.id == from) else { return; };
        let Some(to_index) = self.tabs.iter().position(|tab| tab.id == to) else { return; };
        if from_index == to_index { return; }
        let tab = self.tabs.remove(from_index);
        self.tabs.insert(to_index, tab);
        self.broadcast_browser_data();
    }

    fn close_tab(&mut self,id:u64) {
        let Some(index)=self.tabs.iter().position(|t|t.id==id) else{return;};
        if self.tabs.len()==1 {
            if let Some(tab)=self.tabs.first_mut(){
                match home_page_url() {
                    Ok(url) => if let Err(error)=tab.webview.load_url(&url) { eprintln!("Не удалось открыть домашнюю страницу: {error}"); },
                    Err(error) => { eprintln!("{error}. Открываю Яндекс."); let _=tab.webview.load_url("https://yandex.ru/"); }
                }
                tab.title="EblanBrowser — Домашняя страница".into();tab.url="eblanbrowser://home".into();tab.favicon=None;tab.is_loading=true;
            }
            self.broadcast_browser_data();return;
        }
        self.tabs.remove(index);
        if self.active_tab_id==id {let next=self.tabs.get(index.min(self.tabs.len()-1)).map(|t|t.id).unwrap_or(self.tabs[0].id);self.show_tab(next);} else {self.broadcast_browser_data();}
    }
    fn navigate_home(&mut self,id:u64) {
        if let Some(tab)=self.tabs.iter_mut().find(|t|t.id==id){
            match home_page_url() {
                Ok(url) => if let Err(error)=tab.webview.load_url(&url) { eprintln!("Не удалось открыть домашнюю страницу: {error}"); },
                Err(error) => { eprintln!("{error}. Открываю Яндекс."); let _=tab.webview.load_url("https://yandex.ru/"); }
            }
            tab.title="EblanBrowser — Домашняя страница".into();tab.url="eblanbrowser://home".into();tab.favicon=None;tab.is_loading=true;
        }
        self.broadcast_browser_data();
    }
    fn default_browser_action(&self) {
        let message=register_default_browser();
        let js=format!("if(window.__eblanSetDefaultBrowserStatus)window.__eblanSetDefaultBrowserStatus({});",safe_json(&message));
        for tab in &self.tabs {let _=tab.webview.evaluate_script(&js);}
    }
    fn open_download(&self, id: u64) {
        let path = self.shared.downloads.items.lock().ok().and_then(|items| items.iter().find(|d| d.id == id && d.status == "Завершено").map(|d| PathBuf::from(&d.path)));
        if let Some(path) = path { let _ = open_path(&path); }
    }
    fn open_downloads_folder(&self) { let folder = downloads_dir(); let _ = fs::create_dir_all(&folder); let _ = open_path(&folder); }
    fn clear_downloads(&self) {
        if let Ok(mut items) = self.shared.downloads.items.lock() { items.retain(|d| d.status == "Загружается"); save_json("downloads.json", &*items); }
        self.broadcast_browser_data();
    }
    fn import_happ(&self, input: String) {
        let result = happ_import_url(&input).and_then(|url| open_external(&url).map_err(|e| format!("Не удалось открыть Happ: {e}")));
        let message = result.map(|_| "Ссылка передана системе. Если Happ установлен, он откроется и предложит импортировать профиль.".to_string()).unwrap_or_else(|e| e);
        let js = format!("if(window.__eblanSetClearDataStatus)window.__eblanSetClearDataStatus({});", safe_json(&message));
        for tab in &self.tabs { let _ = tab.webview.evaluate_script(&js); }
    }

    fn print_tab(&self, id: u64) {
        if let Some(tab)=self.tabs.iter().find(|t|t.id==id) { if let Err(error)=tab.webview.print(){ eprintln!("Не удалось открыть печать: {error}"); } }
    }
    fn set_zoom(&mut self, zoom: f64) {
        if !zoom.is_finite() || !(0.5..=2.0).contains(&zoom) { return; }
        let zoom=(zoom*100.0).round()/100.0;
        if let Ok(mut settings)=self.shared.settings.lock() { settings.zoom_level=zoom; save_json("settings.json", &*settings); }
        for tab in &self.tabs { let _=tab.webview.zoom(zoom); }
        self.broadcast_browser_data();
    }
    fn clear_browsing_data(&self) {
        let mut errors=Vec::new();
        for tab in &self.tabs {if let Err(error)=tab.webview.clear_all_browsing_data(){errors.push(error.to_string());}}
        let message=if errors.is_empty(){"Cookies и кэш очищены.".to_string()}else{format!("Не все данные удалось очистить: {}",errors.join("; "))};
        let js=format!("if(window.__eblanSetClearDataStatus)window.__eblanSetClearDataStatus({});",safe_json(&message));
        for tab in &self.tabs {let _=tab.webview.evaluate_script(&js);}
    }
}
impl ApplicationHandler<UserEvent> for BrowserApp {
    fn resumed(&mut self,event_loop:&ActiveEventLoop) {
        if self.window.is_some(){return;}
        #[cfg(target_os="linux")]
        if let Err(error)=gtk::init(){eprintln!("Не удалось запустить GTK: {error}");event_loop.exit();return;}
        let attributes=Window::default_attributes().with_title("EblanBrowser").with_inner_size(WindowLogicalSize::new(1280.0,820.0)).with_window_icon(app_icon());
        let window=match event_loop.create_window(attributes){Ok(w)=>w,Err(e)=>{eprintln!("Не удалось создать окно: {e}");event_loop.exit();return;}};
        self.window=Some(window);
        let context_path = app_data_dir().map(|p| p.join("WebView2"));
        if let Some(path) = context_path.as_ref() {
            if let Err(error) = fs::create_dir_all(path) { eprintln!("Не удалось создать профиль WebView2: {error}"); }
        }
        self.web_context = Some(wry::WebContext::new(context_path));
        let first_arg=env::args().nth(1).filter(|s|is_web_url(s));
        self.add_tab(first_arg);
        if self.tabs.is_empty(){event_loop.exit();return;}
        self.broadcast_browser_data();
    }
    fn user_event(&mut self,_event_loop:&ActiveEventLoop,event:UserEvent) {
        match event {
            UserEvent::RefreshBrowserData=>self.broadcast_browser_data(),
            UserEvent::DownloadProgress{id,bytes_received}=>{if let Ok(mut items)=self.shared.downloads.items.lock(){if let Some(item)=items.iter_mut().find(|d|d.id==id&&d.status=="Загружается"){item.bytes_received=bytes_received;}}self.broadcast_browser_data();},
            UserEvent::NavigateHome(id)=>self.navigate_home(id),
            UserEvent::Navigate(id,url)=>{if let Some(tab)=self.tabs.iter().find(|t|t.id==id){let _=tab.webview.load_url(&url);}}
            UserEvent::Back(id)=>if let Some(t)=self.tabs.iter().find(|t|t.id==id){let _=t.webview.go_back();},
            UserEvent::Forward(id)=>if let Some(t)=self.tabs.iter().find(|t|t.id==id){let _=t.webview.go_forward();},
            UserEvent::Reload(id)=>if let Some(t)=self.tabs.iter().find(|t|t.id==id){let _=t.webview.reload();},
            UserEvent::NewTab=>self.add_tab(None),
            UserEvent::NewTabWithUrl(url)=>self.add_tab(Some(url)),
            UserEvent::SwitchTab(id)=>self.show_tab(id),
            UserEvent::ReorderTabs{from,to}=>self.reorder_tabs(from,to),
            UserEvent::CloseTab(id)=>self.close_tab(id),
            UserEvent::UpdateTabInfo{id,title,url,favicon}=>{if let Some(tab)=self.tabs.iter_mut().find(|t|t.id==id){let title=title.trim().chars().take(100).collect::<String>();tab.title=if title.is_empty(){"Новая вкладка".into()}else{title};tab.url=url;tab.favicon=favicon;}self.broadcast_browser_data();},
            UserEvent::PageLoading{id,is_loading}=>{if let Some(tab)=self.tabs.iter_mut().find(|t|t.id==id){tab.is_loading=is_loading;}self.broadcast_browser_data();},
            UserEvent::SetDefaultBrowser=>self.default_browser_action(),
            UserEvent::ClearBrowsingData=>self.clear_browsing_data(),
            UserEvent::OpenDownload(id)=>self.open_download(id),
            UserEvent::OpenDownloadsFolder=>self.open_downloads_folder(),
            UserEvent::ClearDownloads=>self.clear_downloads(),
            UserEvent::HappImport(input)=>self.import_happ(input),
            UserEvent::OpenHappSite=>{let _=open_external("https://happ.info/");},
            UserEvent::OpenExternal(url)=>{let _=open_external(&url);},
            UserEvent::Print(id)=>self.print_tab(id),
            UserEvent::SetZoom(zoom)=>self.set_zoom(zoom),
            UserEvent::AiResponse{id,reply}=>{if let Some(tab)=self.tabs.iter().find(|t|t.id==id){let js=format!("if(window.__eblanAiReply)window.__eblanAiReply({});",safe_json(&reply));let _=tab.webview.evaluate_script(&js);}},
        }
    }
    fn window_event(&mut self,event_loop:&ActiveEventLoop,_window_id:WindowId,event:WindowEvent) {
        match event {
            WindowEvent::CloseRequested=>event_loop.exit(),
            WindowEvent::Resized(size)=>{if let Some(window)=self.window.as_ref(){let logical=size.to_logical::<u32>(window.scale_factor());let bounds=Rect{position:LogicalPosition::new(0.0,0.0).into(),size:WryLogicalSize::new(logical.width,logical.height).into()};for tab in &self.tabs{let _=tab.webview.set_bounds(bounds);}}}
            _=>{}
        }
    }
    fn about_to_wait(&mut self,_event_loop:&ActiveEventLoop){
        #[cfg(target_os="linux")]
        while gtk::events_pending(){gtk::main_iteration_do(false);}
    }
}

#[cfg(target_os="windows")]
fn register_default_browser() -> String {
    fn add(key:&str,value:Option<&str>,kind:&str,data:&str)->Result<(),String>{
        let mut cmd=Command::new("reg");cmd.args(["add",key]);if let Some(v)=value{cmd.args(["/v",v]);}else{cmd.arg("/ve");}cmd.args(["/t",kind,"/d",data,"/f"]);
        let output=cmd.output().map_err(|e|format!("Не удалось запустить reg.exe: {e}"))?;
        if output.status.success(){Ok(())}else{Err(String::from_utf8_lossy(&output.stderr).trim().to_string())}
    }
    let exe=match env::current_exe(){Ok(p)=>p,Err(e)=>return format!("Не удалось определить путь к программе: {e}")};
    let exe=exe.to_string_lossy().to_string();let open_command=format!("\"{exe}\" \"%1\"");let icon=format!("\"{exe}\",0");
    let operations=[
        (r"HKCU\Software\Classes\EblanBrowserURL",None,"REG_SZ","URL:EblanBrowser URL".to_string()),
        (r"HKCU\Software\Classes\EblanBrowserURL",Some("URL Protocol"),"REG_SZ",String::new()),
        (r"HKCU\Software\Classes\EblanBrowserURL\DefaultIcon",None,"REG_SZ",icon.clone()),
        (r"HKCU\Software\Classes\EblanBrowserURL\shell\open\command",None,"REG_SZ",open_command.clone()),
        (r"HKCU\Software\Classes\EblanBrowserHTML",None,"REG_SZ","EblanBrowser HTML Document".to_string()),
        (r"HKCU\Software\Classes\EblanBrowserHTML\DefaultIcon",None,"REG_SZ",icon.clone()),
        (r"HKCU\Software\Classes\EblanBrowserHTML\shell\open\command",None,"REG_SZ",open_command),
        (r"HKCU\Software\EblanBrowser\Capabilities",Some("ApplicationName"),"REG_SZ","EblanBrowser".to_string()),
        (r"HKCU\Software\EblanBrowser\Capabilities",Some("ApplicationDescription"),"REG_SZ","Браузер EblanBrowser".to_string()),
        (r"HKCU\Software\EblanBrowser\Capabilities",Some("ApplicationIcon"),"REG_SZ",icon),
        (r"HKCU\Software\EblanBrowser\Capabilities\URLAssociations",Some("http"),"REG_SZ","EblanBrowserURL".to_string()),
        (r"HKCU\Software\EblanBrowser\Capabilities\URLAssociations",Some("https"),"REG_SZ","EblanBrowserURL".to_string()),
        (r"HKCU\Software\EblanBrowser\Capabilities\FileAssociations",Some(".htm"),"REG_SZ","EblanBrowserHTML".to_string()),
        (r"HKCU\Software\EblanBrowser\Capabilities\FileAssociations",Some(".html"),"REG_SZ","EblanBrowserHTML".to_string()),
        (r"HKCU\Software\EblanBrowser\Capabilities\FileAssociations",Some(".shtml"),"REG_SZ","EblanBrowserHTML".to_string()),
        (r"HKCU\Software\RegisteredApplications",Some("EblanBrowser"),"REG_SZ",r"Software\EblanBrowser\Capabilities".to_string()),
    ];
    for (key,value,kind,data) in operations { if let Err(e)=add(key,value,kind,&data){return format!("Не удалось зарегистрировать браузер: {e}");} }
    match Command::new("cmd").args(["/C","start","","ms-settings:defaultapps"]).spawn(){Ok(_)=>"EblanBrowser зарегистрирован. В окне Windows выбери его как браузер по умолчанию для HTTP и HTTPS.".into(),Err(e)=>format!("Браузер зарегистрирован, но не удалось открыть настройки Windows: {e}")}
}
#[cfg(not(target_os="windows"))]
fn register_default_browser() -> String {
    "Автоматическая регистрация браузера по умолчанию реализована для Windows. Выбери EblanBrowser в системных настройках приложений своей ОС, когда он будет установлен.".into()
}

fn main() {
    let event_loop=EventLoop::<UserEvent>::with_user_event().build().expect("Не удалось создать цикл событий");
    let proxy=event_loop.create_proxy();
    let app=BrowserApp{
        window:None,tabs:Vec::new(),web_context:None,active_tab_id:1,next_tab_id:1,
        shared:SharedData{pinned_pages:Arc::new(Mutex::new(load_pinned_pages())),settings:Arc::new(Mutex::new(load_json::<BrowserSettings>("settings.json").sanitized())),downloads:{let store=DownloadStore::default();if let Ok(mut items)=store.items.lock(){*items=load_downloads();store.next_id.store(items.iter().map(|d|d.id).max().unwrap_or(0)+1,std::sync::atomic::Ordering::Relaxed);}store}},
        event_proxy:proxy,
    };
    let mut app=app;
    if let Err(error)=event_loop.run_app(&mut app){eprintln!("Ошибка приложения: {error}");}
}


#[cfg(test)]
mod tests {
    use super::{clean_download_name, happ_import_url, is_external_app_url, is_web_url, BrowserSettings};

    #[test]
    fn local_home_page_url_is_normalized_and_restricted_to_expected_file() {
        let root = std::env::temp_dir().join("EblanBrowser тестовая папка");
        let expected = url::Url::from_file_path(root.join("home page.html")).unwrap().to_string();
        let same = expected.clone();
        assert!(super::is_home_page_url(&same, &expected));
        let other = url::Url::from_file_path(root.join("secret.txt")).unwrap().to_string();
        assert!(!super::is_home_page_url(&other, &expected));
    }

    #[test]
    fn accepts_only_http_and_https_navigation_urls() {
        assert!(is_web_url("https://example.com/path"));
        assert!(is_web_url("http://localhost:3000"));
        assert!(!is_web_url("javascript:alert(1)"));
        assert!(!is_web_url("file:///C:/Windows/win.ini"));
        assert!(!is_web_url("https://example.com/with space"));
    }

    #[test]
    fn sanitizes_download_file_names() {
        assert_eq!(clean_download_name("../../evil:name?.exe"), "_.._evil_name_.exe");
        assert_eq!(clean_download_name("..."), "download.bin");
    }

    #[test]
    fn sanitizes_settings_before_persisting() {
        let settings = BrowserSettings {
            theme: "not-a-theme".into(),
            accent_color: "violet".into(),
            search_engine: "unsafe-search".into(),
            zoom_level: 5.0,
            ..BrowserSettings::default()
        }.sanitized();
        assert_eq!(settings.theme, "midnight");
        assert_eq!(settings.accent_color, "#a78bfa");
        assert_eq!(settings.search_engine, "yandex");
        assert_eq!(settings.zoom_level, 1.0);
    }

    #[test]
    fn external_protocols_are_allowlisted() {
        assert!(is_external_app_url("mailto:hello@example.com"));
        assert!(is_external_app_url("happ://crypto"));
        assert!(is_external_app_url("vless://server.example?id=1"));
        assert!(!is_external_app_url("javascript:alert(1)"));
        assert!(!is_external_app_url("file:///C:/Windows/win.ini"));
    }

    #[test]
    fn validates_happ_import_schemes() {
        assert!(happ_import_url("https://example.com/subscription").unwrap().starts_with("happ://add/https://"));
        assert_eq!(happ_import_url("vless://server.example?id=1").unwrap(), "vless://server.example?id=1");
        assert_eq!(happ_import_url("hysteria2://server.example").unwrap(), "hysteria2://server.example");
        assert!(happ_import_url("javascript:alert(1)").is_err());
    }
}
