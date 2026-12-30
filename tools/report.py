"""Offline, human-readable score sheet and event comparison for two frozen M1 runs."""
import argparse
import csv
from html import escape
import os
from pathlib import Path
from urllib.parse import quote

from .verify import verify
from .workspace import ROOT, M1, stamp, require, save

OPPONENTS = {"vera": "VERA AI", "skylyn": "SkyLyn"}
OUTCOMES = {"loss":"负", "win":"胜", "timeout":"超时", "draw":"平", "technical_loss":"技术负",
            "disqualified":"违规", "opponent_failure":"对手失效"}
EVENTS = [("scout_visual","侦察目击"),("deposit","回矿入账"),("tank","首辆坦克"),
          ("first_fire","战车开火"),("assault","主动进攻")]
COLORS = ["#337a91","#2c8268","#b77a19","#a74d9f","#c13a38"]


def link(out, target, text):
    ref = os.path.relpath(target, out).replace("\\","/")
    return f'<a href="{quote(ref)}">{escape(text)}</a>'


def csv_rows(dest, rows):
    fields = [k for k in rows[0] if k != "status"] + list(rows[0]["status"])
    with dest.open("x",encoding="utf-8-sig",newline="") as f:
        writer = csv.DictWriter(f,fields,extrasaction="ignore",lineterminator="\n")
        writer.writeheader()
        for item in rows:
            writer.writerow({**item, **item["status"]})


def display(x):
    return f"{x:,}" if x is not None else "—"


def banner(rows, op):
    group = [r for r in rows if r["opponent"] == op]
    wins = sum(x["outcome"]=="win" for x in group)
    losses = sum(x["outcome"]=="loss" for x in group)
    pairs = sum(all(x["outcome"]=="win" for x in group if x["map"]==m)
                for m in sorted({x["map"] for x in group}))
    return f"""<article class="score"><span>对阵 {OPPONENTS[op]}</span>
        <strong>{wins}<em> 胜 </em>{losses}<em> 负</em></strong>
        <div class="track"><i style="width:{100*wins/len(group)}%"></i></div>
        <small>两起点都赢的地图　{pairs} / 2</small></article>"""


def timeline(r, scale):
    ticks=r["ticks"]
    parts=[]
    for i,(k,name) in enumerate(EVENTS):
        if r[k] is not None:
            parts.append(f'<i title="{name} {display(r[k])}" class="event e{i}" style="left:{100*r[k]/scale:.3f}%;background:{COLORS[i]}"></i>')
    label=f'{r["id"]:03}　{OPPONENTS[r["opponent"]]}'
    return f"""<div class="time-row"><span>{label}</span>
        <div class="lane"><b style="width:{100*ticks/scale:.3f}%"></b>{''.join(parts)}</div>
        <span class="tr {r['outcome']}">{display(ticks)}　{OUTCOMES[r['outcome']]}</span></div>"""


def row(r, root, out):
    folder=root/f"{r['id']:03}"
    files=[link(out,folder/"stdout.txt","日志"),link(out,folder/"result.json","审计"),
           link(out,folder/"frames.txt","帧哈希")]
    if "replay" in r:
        files.append(link(out,ROOT/r["replay"],"回放"))
    line = [str(r["start"])] + [display(r[k]) for k,_ in EVENTS] + [display(r["ticks"])]
    cells = "".join(f"<td>{v}</td>" for v in line)
    return f"""<tr><th>{r['id']:03}</th><td class="tl">{r['name'].split('（')[0]}</td>
        <td class="tl">{OPPONENTS[r['opponent']]}</td>{cells}
        <td class="{r['outcome']}">{OUTCOMES[r['outcome']]}</td></tr>
        <tr class="more"><td colspan="11"><details><summary>第 {r['id']:03} 局的经济、战损与原始记录</summary>
        <p>首次发现建筑 {display(r['found_base'])} 步　·　首次出击 {display(r['assault_size'])} 个单位　·　坦克同时在场峰值 {r['peak_tanks']} 辆</p>
        <p>累计支出 {display(r['spent'])}　·　低电力 {display(r['low_power'])} 步　·　己方单位损失 {r['own_losses']}　·　建筑损失 {r['buildings_lost']}</p>
        <p>P99 {display(r['p99'])}　·　峰值 {display(r['peak'])}　·　控制权检查 {display(r['guards'])} 次　·　终局 <code>{r['final']}</code></p>
        <p>{'　'.join(files)}</p></details></td></tr>"""


def section(rows, root, out, scale, label):
    status = sum(all(r["status"].values()) for r in rows)
    certs = [r for r in rows if "replay" in r]
    legend="".join(f'<span><i style="background:{COLORS[i]}"></i>{title}</span>'
                   for i,(_,title) in enumerate(EVENTS))
    labels="".join(f"<span>{display(round(n*scale/4))}</span>" for n in range(5))
    charts="".join(timeline(r,scale) for r in rows)
    metrics = "".join(row(r,root,out) for r in rows)
    return f"""<div class="panel {label}">
      <div class="cards">{banner(rows,'vera')}{banner(rows,'skylyn')}
      <article class="score"><span>功能与审计通过</span><strong>{status}<em> / 8 局</em></strong>
      <small>{len(certs)} 局回放重算<br>{display(sum(r['ticks'] for r in certs))} 个逐帧哈希一致</small></article></div>
      <div class="section-title"><h2>接敌与出击</h2><small>模拟步 · 从开局起算</small></div>
      <div class="legend">{legend}</div>
      <div class="timeline"><div class="time-row"><small>场次 / 对手</small>
      <div class="axis">{labels}</div><small class="tr">终局 / 胜负</small></div>{charts}</div>
      <p class="caption">每一行是一局，灰线止于终局。战车开火早于主动进攻，表示部队出击前已有交火。</p>
      <div class="section-title"><h2>逐局记录</h2><small>单击每局下方的摘要查看细节</small></div>
      <div class="scroll"><table><thead><tr><th>编号</th><th>地图</th><th>对手</th><th>起点</th><th>目击</th><th>回矿</th>
      <th>首车</th><th>开火</th><th>进攻</th><th>终局</th><th>结果</th></tr></thead>
      <tbody>{metrics}</tbody></table></div>
      <div class="section-title"><h2>控制与性能</h2></div>
      <div class="audit">最高单局 P99　<b>{display(max(r['p99'] for r in rows))}</b>
      <span>单步峰值　<b>{display(max(r['peak'] for r in rows))}</b></span>
      <span>完整控制　<b>{sum(r['status']['control'] for r in rows)} / 8</b></span>
      <span>低电力累计　<b>{display(sum(r['low_power'] for r in rows))} 步</b></span></div>
      <p class="caption">P99 目标 350,000，宿主上限 500,000 次操作。控制检查包括开局和每一帧结束时的席位、控制域、援助状态及模块运行状态。</p>
      <footer>SHA-256　<code>{rows[0]['sha256']}</code><br>
      {link(out,root/"paired-test.txt","同观测指令检查")}　{link(out,root/"environment.json","环境指纹")}　{link(out,out/(label+".csv"),"逐局 CSV")}</footer>
    </div>"""


def render(a_root, b_root, proof, dest):
    a = verify(a_root,proof,all_replays=True)
    b = verify(b_root)
    require(tuple(x["id"] for x in b)==M1 and all(all(r["status"].values()) for r in a+b),
            "incomplete M1, inspect raw audit before reporting")
    dest.mkdir(parents=True)
    scale = ((max(x["ticks"] for x in a+b)+3999)//4000)*4000
    for label, data in [("A",a),("B",b)]:
        save(dest/(label+".json"),data)
        csv_rows(dest/(label+".csv"), data)
    comparison=[]
    for x,y in zip(a,b):
        comparison.append(f"""<tr><th>{x['id']:03}</th><td>{display(x['tank'])}</td><td>{display(y['tank'])}</td>
         <td>{y['tank']-x['tank']:+,}</td><td>{y['assault']-x['assault']:+,}</td>
         <td>{y['ticks']-x['ticks']:+,}</td><td>{OUTCOMES[x['outcome']]} → {OUTCOMES[y['outcome']]}</td></tr>""")
    template=Path(__file__).with_name("report.html").read_text(encoding="utf8")
    html=template.replace("@@A@@",section(a,a_root,dest,scale,"A")).replace(
        "@@B@@",section(b,b_root,dest,scale,"B")).replace("@@COMPARISON@@","".join(comparison))
    (dest/"index.html").write_text(html,encoding="utf8",newline="\n")
    return dest


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("a",type=Path)
    ap.add_argument("b",type=Path)
    ap.add_argument("--proof",type=Path,action="append",default=[])
    ap.add_argument("--out",type=Path)
    args=ap.parse_args()
    out=(args.out or ROOT/"runs"/("report-"+stamp())).resolve()
    print(render(args.a.resolve(),args.b.resolve(),[p.resolve() for p in args.proof],out))
