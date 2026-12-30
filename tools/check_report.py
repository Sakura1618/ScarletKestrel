"""Exercise all controls and links of the local M2+ report in an isolated headless browser."""
from argparse import ArgumentParser
from html import escape, unescape
import json
import os
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit

from .workspace import ROOT, LAB, stamp, require, save


PROBE = """
<script>
try {
  const failures=[],checked=[];
  const must=(v,message)=>{if(!v)failures.push(message)};
  const $=s=>document.querySelector(s);
  const all=s=>Array.from(document.querySelectorAll(s));
  const links=new Set();
  const box=el=>el.getBoundingClientRect();
  const checkLayout=()=>{
    must(document.documentElement.scrollWidth<=innerWidth+1,"horizontal overflow "+innerWidth);
    for(const button of all("button")) {
      must(button.scrollWidth<=button.clientWidth+1,"button clip "+button.innerText);
      must(box(button).width>24 && box(button).height>=32,"hit target "+button.innerText);
    }
    const cols=all(".series:not(.head)");
    must(cols.length===8,"map count");
    for(const row of cols) {
      const rects=Array.from(row.children,box);
      rects.forEach((a,j)=>rects.slice(j+1).forEach(b=>{
        must(a.right<=b.left+.5||b.right<=a.left+.5||a.bottom<=b.top+.5||b.bottom<=a.top+.5,"overlap");
      }));
    }
  };
  const sides=all("button[data-side]");
  must(sides.length===2,"side count");
  for(const side of sides) {
    side.click();
    must(side.getAttribute("aria-pressed")==="true","active side");
    checkLayout();
    const entries=all("button[data-no]");
    must(entries.length===48,"game count");
    for(const b of entries) {
      const id=Number(b.dataset.no),g=data.rows[id-1];
      b.click();
      must(side.dataset.side===g.opponent,"opponent");
      must($("#detail .tag").textContent==="#"+String(id).padStart(3,"0"),"wrong id");
      must($("#detail").textContent.includes(g.name)&&$("#detail").textContent.includes(g.final),"details");
      must(all(".unit[aria-pressed=true]").length===1 && b.getAttribute("aria-pressed")==="true","pressed");
      must($("#detail").scrollWidth<=$("#detail").clientWidth+1,"clipped details");
      must(all("#detail a").length===7,"case links");
      for(const a of all("a"))links.add(a.getAttribute("href"));
      checked.push(id);
    }
  }
  const log={width:innerWidth,failures,checked,links:Array.from(links),dark:matchMedia("(prefers-color-scheme:dark)").matches};
  parent.document.body.setAttribute("data-qc",encodeURIComponent(JSON.stringify(log)));
} catch(err) {parent.document.body.setAttribute("data-qc",encodeURIComponent(JSON.stringify({error:String(err)})));}
</script>
"""


def run(report, chrome, screenshots=False):
    scratch=LAB/"scratch"/("report-qc-"+stamp())
    scratch.mkdir()
    preview=scratch/"check.html"
    markup=report.read_text("utf8")
    require(markup.count("</body>")==1, "missing report")
    stats=[]
    targets=None
    quiet=dict(creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0),timeout=90)
    for width in (1360,1024,740,390,320):
        # The Windows headless window has a minimum width. A same-origin srcdoc
        # frame sets the real target viewport, including widths below 500 px.
        page=markup.replace("</body>",PROBE+"</body>")
        wrapper=('<!doctype html><meta charset="utf-8"><body style="margin:0">'
                 f'<iframe style="display:block;border:0;width:{width}px;height:3000px" '
                 f'srcdoc="{escape(page,quote=True)}"></iframe></body>')
        preview.write_text(wrapper,encoding="utf8")
        cmd=[str(chrome),"--headless=new","--no-first-run","--no-default-browser-check",
             "--disable-background-networking","--disable-extensions","--disable-sync",
             "--no-proxy-server","--disable-component-update","--disable-gpu",
             "--user-data-dir="+str(scratch/"profile"),"--force-device-scale-factor=1",
             f"--window-size={width},{2450 if width<500 else 1200}"]
        if width in (390,1024):
            cmd.append("--force-dark-mode")
        out=subprocess.run([*cmd,"--dump-dom",preview.as_uri()],capture_output=True,check=True,**quiet)
        content=out.stdout.decode("utf8","replace")
        match=re.search(r' data-qc="([^"]+)"',content)
        require(match,"no UI receipt")
        data=json.loads(unquote(unescape(match.group(1))))
        require(not data.get("error"),str(data))
        require(data["width"]==width,"wrong viewport size")
        require(sorted(data["checked"])==list(range(1,97)),"missing controls")
        require(not data["failures"],str(data["failures"][:6]))
        urls=data["links"]
        require(targets is None or targets==urls, "different mobile links")
        targets=urls
        for u in urls:
            parts=urlsplit(u)
            require(not parts.netloc and not parts.scheme,"external link")
            path=(report.parent/unquote(parts.path)).resolve()
            require(path.is_relative_to(ROOT) and path.is_file(),f"missing file {u}")
        item=dict(width=data["width"],buttons=len(data["checked"])+2,links=len(urls),
                  dark=data["dark"],failures=[])
        print(item,flush=True)
        stats.append(item)
        if screenshots and width in (1360,390):
            preview.write_text(wrapper.replace(escape(PROBE,quote=True),""),encoding="utf8")
            subprocess.run([*cmd,"--screenshot="+str(scratch/f"{width}.png"),preview.as_uri()],
                           capture_output=True,check=True,**quiet)
    save(scratch/"result.json",stats)
    print(scratch)


if __name__=="__main__":
    parser=ArgumentParser()
    parser.add_argument("report",type=Path)
    parser.add_argument("--screenshots",action="store_true")
    parser.add_argument("--chrome",type=Path,default=Path(os.environ.get("ProgramFiles",".")) /
                        "Google/Chrome/Application/chrome.exe")
    opt=parser.parse_args()
    run(opt.report.resolve(), opt.chrome.resolve(), opt.screenshots)
