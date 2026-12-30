"""Local-only report validation. Verify the visible score and every fixture's evidence links."""
from argparse import ArgumentParser
from html import escape, unescape
import json
import os
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit

from .workspace import ROOT, LAB, stamp, require, save
from . import m3

# A hidden, same-origin srcdoc imposes an exact CSS layout viewport on Windows.
PROBE = """
<script>
try {
  const errors=[],keys=[],hrefs=new Set();
  const must=(ok,msg)=>{if(!ok && errors.length<12)errors.push(msg)};
  const layout=()=>{must(document.documentElement.scrollWidth<=innerWidth+1,"overflow "+innerWidth);
    for(const e of document.querySelectorAll("button")){
      must(e.getBoundingClientRect().height>=32,"small "+e.textContent);
      must(e.scrollWidth<=e.clientWidth+1,"clip "+e.textContent);
    }
    for(const e of document.querySelectorAll(".grid,.games,.pair")){
      const r=Array.from(e.children,c=>c.getBoundingClientRect());
      r.forEach((a,i)=>r.slice(i+1).forEach(b=>must(
          a.right<=b.left+.5||b.right<=a.left+.5||a.bottom<=b.top+.5||b.bottom<=a.top+.5,"overlap")));
    }
  };
  const allTiles=Array.from(document.querySelectorAll("button.tile"));
  must(allTiles.length===18,"matrix");
  const rowsHere=JSON.parse(document.querySelector("#dataset").textContent);
  const matches=rowsHere.rows;
  for(const choice of allTiles) {
    choice.click();
    const panel=matches.filter(r=>r.opponent===choice.dataset.op&&r.pair===choice.dataset.pair);
    const games=Array.from(document.querySelectorAll(".game"));
    const expected=panel.filter(r=>r.result==="win").length;
    must(choice.firstChild.nodeValue===String(expected),"wrong total");
    must(games.length===48&&panel.length===48,"coverage");
    must(document.querySelectorAll('.tile[aria-pressed="true"]').length===1,"selection");
    layout();
    for(const g of games){
        g.click();
        const rec=panel.find(r=>r.key===g.dataset.key);
        const detail=document.querySelector("#detail");
        must(detail.textContent.includes(rec.key)&&detail.textContent.includes(rec.name)
             &&detail.textContent.includes(rec.final),"wrong detail "+rec.key);
        must(detail.scrollWidth<=detail.clientWidth+1,"detail clip "+rec.key);
        must(g.getAttribute("aria-pressed")==="true","not selected");
        const links=Array.from(detail.querySelectorAll("a"));
        must(links.length===4+(rowsHere.meta.proof?3:0)+(rowsHere.meta.base?1:0),"links "+rec.key);
        if(rowsHere.meta.base) {
            const [protocol,ref]=rowsHere.meta.base.split("-");
            const name=ref.toUpperCase();
            const dest=rowsHere.paths.base+"/"+rec.key+"/result.json";
            const other=links.find(a=>a.getAttribute("href")===dest);
            must(protocol==="m3"&&rowsHere.paths.base.endsWith("/"+rowsHere.meta.base),"baseline path");
            must(!!other&&other.textContent===name+" 对照","wrong comparison link "+rec.key);
            must(detail.textContent.includes(name+" 同场")&&detail.textContent.includes(Number(rec.prior_ticks).toLocaleString("zh-CN")+" 步"),"wrong comparison label "+rec.key);
        }
        for(const a of links){
            const href=a.getAttribute("href");
            must(href.includes(rec.key+"/"),"wrong fixture link");
            hrefs.add(href);
        }
        keys.push(rec.key);
    }
  }
  for(const a of document.querySelectorAll("nav a"))hrefs.add(a.getAttribute("href"));
  const report={errors,width:innerWidth,keys,links:Array.from(hrefs),dark:matchMedia("(prefers-color-scheme:dark)").matches};
  parent.document.body.dataset.qc=encodeURIComponent(JSON.stringify(report));
} catch(e){
  parent.document.body.dataset.qc=encodeURIComponent(JSON.stringify({error:String(e)}));
}
</script>"""


def verify(report, chrome, screenshots=False):
    dest=LAB/"scratch"/("m3-ui-"+stamp())
    dest.mkdir()
    print(dest,flush=True)
    raw=report.read_text("utf8")
    receipts=[]
    reference=None
    for width in (1400,1024,740,390,320):
        page=dest/("frame-"+str(width)+".html")
        def wrapper(html):
            return ('<!doctype html><meta charset="UTF-8"><body style="margin:0">'
                    f'<iframe style="border:none;display:block;width:{width}px;height:3200px" '
                    f'srcdoc="{escape(html,quote=True)}"></iframe></body>')
        page.write_text(wrapper(raw.replace("</body>",PROBE+"</body>")),encoding="utf8")
        argv=[str(chrome),"--headless=new","--no-first-run","--no-default-browser-check",
              "--disable-background-networking","--disable-extensions","--disable-sync",
              "--disable-component-update","--no-proxy-server","--disable-gpu",
              "--user-data-dir="+str(dest/"profile"),"--force-device-scale-factor=1",
              f"--window-size={width},{2300 if width<500 else 1360}"]
        if width in (390,1024):
            argv.append("--force-dark-mode")
        def show(action):
            return subprocess.run(argv+[action,page.as_uri()],capture_output=True,check=True,timeout=120,
                                  creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
        out=show("--dump-dom").stdout.decode("utf8",errors="replace")
        m=re.search(' data-qc="([^"]+)"',out)
        require(m,"no browser result")
        data=json.loads(unquote(unescape(m[1])))
        require("error" not in data,"report failure "+str(data.get("error")))
        require(data["width"]==width and not data["errors"],f"layout {width} {data['errors']}")
        require(sorted(data["keys"])==sorted(m3.FULL),"incomplete report")
        urls=data["links"]
        if reference is None:
            reference=urls
            for u in urls:
                url=urlsplit(u)
                require(not url.scheme and not url.netloc,"remote link")
                source=(report.parent/unquote(url.path)).resolve()
                require(source.is_relative_to(ROOT) and source.is_file(),f"broken link {u}")
        require(reference==urls,"link sets differ")
        row=dict(width=width,dark=data["dark"],links=len(urls),cases=len(data["keys"]),errors=data["errors"])
        print(row,flush=True)
        receipts.append(row)
        if screenshots and width in (1400,390):
            page.write_text(wrapper(raw),encoding="utf8")
            show("--screenshot="+str(dest/f"{width}.png"))
    save(dest/"checks.json",receipts)
    return receipts


if __name__=="__main__":
    p=ArgumentParser()
    p.add_argument("report",type=Path)
    p.add_argument("--chrome",type=Path,default=Path(os.environ["ProgramFiles"])/"Google/Chrome/Application/chrome.exe")
    p.add_argument("--screenshots",action="store_true")
    a=p.parse_args()
    verify(a.report.resolve(),a.chrome.resolve(),a.screenshots)

