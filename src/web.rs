//! UI-objeto do ARA 592: um álbum de selos/moedas aberto sobre a mesa —
//! lombada central, páginas creme com bolsos transparentes, selos com
//! picotes, moedas redondas e uma lupa que amplia a peça tocada.
//! Servidor HTTP mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{acervo_do_json, analisar};

pub const PORTA_PADRAO: u16 = 5920;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 592 — Colecionismo · álbum de selos e moedas</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#3d2718;
background:radial-gradient(ellipse at 50% 20%,#7a5c3e,#4a3421 80%);min-height:100vh;
padding:24px 12px 40px}
h1{color:#f3ead2;text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#e0d2ac;text-align:center;margin:6px 0 18px;font-style:italic}
.album{max-width:1020px;margin:0 auto;display:flex;position:relative;
box-shadow:0 22px 48px rgba(0,0,0,.55);border-radius:8px}
.pagina{flex:1;background:linear-gradient(90deg,#efe3c4,#f7efda 12%);
padding:20px 22px 24px;min-height:560px;position:relative}
.pagina.esq{border-radius:8px 0 0 8px;background:linear-gradient(270deg,#e9dbb8,#f7efda 14%)}
.pagina.dir{border-radius:0 8px 8px 0}
.lombada{width:34px;background:linear-gradient(90deg,#4a2e1e,#6b4630 50%,#4a2e1e);
position:relative;flex:none}
.lombada i{position:absolute;left:50%;transform:translateX(-50%);width:17px;height:17px;
border-radius:50%;background:#f3ead2;border:3px solid #33200f;box-shadow:inset 0 2px 3px rgba(0,0,0,.4)}
.etiqueta{border:2px solid #8a6a3d;background:#fffaf0;text-align:center;padding:7px;
font-variant:small-caps;letter-spacing:2px;font-weight:bold;margin-bottom:14px}
h2{font-variant:small-caps;letter-spacing:2px;font-size:18px;margin:16px 0 10px;
border-bottom:2px solid #c9b586;padding-bottom:4px}
.bolso{background:rgba(255,255,255,.42);border:1px dashed #b9a888;border-radius:3px;
padding:10px 10px 4px;margin-bottom:14px;box-shadow:inset 0 -8px 10px rgba(185,168,136,.35)}
.bolso .rotulo{font-size:13px;font-variant:small-caps;letter-spacing:1px;color:#6b5138;
display:flex;justify-content:space-between;margin-bottom:8px}
.fileira{display:flex;flex-wrap:wrap;gap:12px}
.selo{width:104px;cursor:pointer;border:none;background:transparent;font:inherit;padding:0}
.selo .picote{background:#fffdf4;padding:5px;
background-image:radial-gradient(circle at 4px 4px,transparent 3px,#fffdf4 3.5px);
background-size:9px 9px;box-shadow:0 2px 5px rgba(61,39,24,.35)}
.selo .arte{height:74px;display:flex;flex-direction:column;align-items:center;justify-content:center;
color:#fff;text-align:center;padding:4px}
.selo .arte b{font-size:11px;line-height:1.25}
.selo .arte small{font-size:10px;opacity:.9}
.selo figcaption,.moeda figcaption{font-size:11px;text-align:center;margin-top:4px;color:#5d4429}
.moeda{width:92px;cursor:pointer;border:none;background:transparent;font:inherit;padding:0}
.moeda .disco{width:80px;height:80px;margin:0 auto;border-radius:50%;
background:radial-gradient(circle at 35% 30%,#f2d98c,#c9a13f 55%,#8a6a1d);
border:3px solid #8a6a1d;box-shadow:inset 0 0 0 4px rgba(255,248,220,.55),0 3px 6px rgba(61,39,24,.4);
display:flex;flex-direction:column;align-items:center;justify-content:center;color:#5d440e}
.moeda .disco b{font-size:13px}.moeda .disco small{font-size:10px}
.faltante{opacity:.45;filter:grayscale(.7)}
.faltante .arte{background:repeating-linear-gradient(45deg,#d8cba6 0 6px,#cbbc92 6px 12px)!important;color:#6b5138}
.lupa{width:250px;height:250px;margin:6px auto;border-radius:50%;position:relative;
border:11px solid #7a4a21;background:radial-gradient(circle at 35% 30%,rgba(255,255,255,.75),rgba(220,238,244,.35) 60%);
box-shadow:0 10px 24px rgba(61,39,24,.45),inset 0 0 34px rgba(255,255,255,.6);
display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:26px}
.lupa:after{content:"";position:absolute;bottom:-86px;right:-30px;width:26px;height:104px;
background:linear-gradient(90deg,#5b3a2a,#8a5a34);border-radius:13px;transform:rotate(38deg);
box-shadow:0 6px 12px rgba(0,0,0,.35)}
.lupa b{font-size:19px;line-height:1.3}.lupa .valor{font-size:22px;color:#2e6f5e;font-weight:bold}
.lupa small{color:#6b5138;font-style:italic}
.linha{display:flex;justify-content:space-between;gap:12px;border-bottom:1px dashed #c9b586;
padding:6px 2px;font-size:15px}
.barra{background:#e4d9bd;height:15px;flex:1;align-self:center}
.barra i{display:block;height:100%;background:#2e6f5e}
.barra.ouro i{background:#b8862b}
.abas{display:flex;gap:6px;flex-wrap:wrap;margin-bottom:4px}
.aba{font:inherit;font-size:14px;padding:6px 14px;cursor:pointer;border:2px solid #8a6a3d;
border-bottom:none;border-radius:9px 9px 0 0;background:#e3d3a8;color:#5d4429}
.aba.ativa{background:#fffaf0;font-weight:bold}
label{display:block;font-size:13px;margin:8px 0 2px;color:#6b5138}
input,select{width:100%;font:inherit;font-size:14px;padding:6px;border:1px solid #c9b586;
border-radius:3px;background:rgba(255,255,255,.7)}
button.acao{font:inherit;font-size:15px;padding:8px 18px;margin-top:12px;cursor:pointer;
background:#2e6f5e;color:#fff;border:2px solid #1f4d40;border-radius:20px}
.alerta{color:#9c3a24;font-size:14px;padding:4px 0;border-bottom:1px dashed #c9b586}
.rodape{text-align:center;color:#e0d2ac;margin-top:22px;font-size:13px;font-style:italic}
@media(max-width:760px){.album{flex-direction:column}.lombada{width:auto;height:26px}
.lombada i{display:none}}
</style></head><body>
<h1>ARA 592 — Colecionismo</h1>
<p class="sub">coleções, raridades, valores e organização do acervo · álbum aberto, lupa na mão · 100% local</p>
<div class="album">
  <section class="pagina esq">
    <div class="etiqueta" id="etiqueta">Álbum do acervo</div>
    <div id="bolsos">abrindo o álbum…</div>
  </section>
  <div class="lombada" id="lombada"></div>
  <section class="pagina dir">
    <div class="abas" id="abas"></div>
    <div id="conteudo"></div>
  </section>
</div>
<p class="rodape">os valores são os estimados informados por você — este álbum nunca inventa
preço de mercado nem consulta catálogo externo</p>
<script>
let dados=null, aba="Lupa", sel=null;
const $=id=>document.getElementById(id);
const reais=c=>c==null?"sem valor informado":
  "R$ "+(c/100).toLocaleString("pt-BR",{minimumFractionDigits:2});
const pct=v=>String(v).replace(".",",")+"%";
const CORES=["#2e6f5e","#9c3a24","#31517d","#7a4a7d","#b8862b","#4d6b2f"];
for(let i=0;i<5;i++){const f=document.createElement("i");
  f.style.top=(8+i*21)+"%";$("lombada").appendChild(f);}
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  sel=dados.itens[0]; montarBolsos(); montarAbas(); mostrar();
}
function ehMoeda(it){return /moeda/i.test(it.serie);}
function montarBolsos(){
  $("etiqueta").textContent="Álbum de "+dados.analise.colecionador;
  $("bolsos").innerHTML=dados.analise.series.map((s,si)=>{
    const itens=dados.itens.filter(i=>i.serie===s.nome);
    const pecas=itens.map(it=>ehMoeda(it)
      ?`<button class="moeda" data-nome="${it.nome}"><span class="disco">
         <b>${it.nome.split(" ")[0]}</b><small>${it.ano||""}</small></span>
         <figcaption>${it.nome}${it.quantidade>1?" ×"+it.quantidade:""}</figcaption></button>`
      :`<button class="selo" data-nome="${it.nome}"><span class="picote"><span class="arte"
         style="background:${CORES[si%CORES.length]}"><b>${it.nome}</b>
         <small>${it.ano||""} · ${it.raridade}</small></span></span>
         <figcaption>${it.nome}${it.quantidade>1?" ×"+it.quantidade:""}</figcaption></button>`
    ).join("");
    const faltam=s.faltantes.map(n=>
      `<button class="selo faltante" data-falta="${n}"><span class="picote"><span class="arte">
       <b>falta</b><small>${n}</small></span></span><figcaption>${n}</figcaption></button>`).join("");
    return `<div class="bolso"><div class="rotulo"><span>${s.nome}</span>
      <span>${s.possuidos}/${s.esperados} · ${pct(s.completude_pct)}</span></div>
      <div class="fileira">${pecas}${faltam}</div></div>`;
  }).join("");
  document.querySelectorAll("[data-nome]").forEach(b=>b.onclick=()=>{
    sel=dados.itens.find(i=>i.nome===b.dataset.nome); aba="Lupa"; montarAbas(); mostrar();});
  document.querySelectorAll("[data-falta]").forEach(b=>b.onclick=()=>{
    sel={nome:b.dataset.falta,serie:"faltante da série",ano:null,
      conservacao:"—",raridade:"—",valor_estimado_centavos:null,quantidade:0};
    aba="Lupa"; montarAbas(); mostrar();});
}
function montarAbas(){
  $("abas").innerHTML=["Lupa","Totais","Duplicatas","Nova peça"].map(a=>
    `<button class="aba ${a===aba?"ativa":""}" data-aba="${a}">${a}</button>`).join("");
  document.querySelectorAll(".aba").forEach(b=>b.onclick=()=>{
    aba=b.dataset.aba; montarAbas(); mostrar();});
}
function mostrar(){
  const a=dados.analise;
  if(aba==="Lupa"){
    $("conteudo").innerHTML=`<h2>Sob a lupa</h2><div class="lupa">
      <b>${sel.nome}</b><span>${sel.serie}${sel.ano?" · "+sel.ano:""}</span>
      <span>conservação: ${sel.conservacao} · raridade registrada: ${sel.raridade}</span>
      <span class="valor">${reais(sel.valor_estimado_centavos)}</span>
      <small>${sel.quantidade?sel.quantidade+" exemplar(es) no álbum":"ainda não está no álbum"}
      · valor informado por você</small></div>
      <div style="height:74px"></div>
      <div class="linha"><span>peças no acervo</span><b>${a.pecas} (${a.registros} registros)</b></div>
      <div class="linha"><span>valor total informado</span>
        <b>${reais(a.valor_total_informado_centavos)}</b></div>
      <div class="linha"><span>sem valor informado</span><b>${a.itens_sem_valor} registro(s)</b></div>
      <div class="linha"><span>extras duplicados</span><b>${a.extras_total}</b></div>`;
  } else if(aba==="Totais"){
    $("conteudo").innerHTML=`<h2>Por série</h2>`+a.series.map(s=>`
      <div class="linha"><span style="width:190px">${s.nome}<br>
        <small>faltam: ${s.faltantes.join(", ")||"nada — série completa"}</small></span>
        <span class="barra"><i style="width:${s.completude_pct}%"></i></span>
        <b>${pct(s.completude_pct)}</b></div>
      <div class="linha"><span>valor informado da série</span>
        <b>${reais(s.valor_informado_centavos)}</b></div>`).join("")
      +`<h2>Por raridade registrada</h2>`+a.por_raridade.map(r=>
        `<div class="linha"><span>${r.raridade}</span>
         <b>${r.pecas} peça(s) · ${reais(r.valor_informado_centavos)}</b></div>`).join("")
      +`<h2>Por conservação</h2>`+a.por_conservacao.map(c=>
        `<div class="linha"><span>${c.conservacao}</span><b>${c.pecas} peça(s)</b></div>`).join("")
      +`<h2>Mais valiosas (valor informado)</h2>`+a.mais_valiosos.map(i=>
        `<div class="linha"><span>${i.nome}</span><b>${reais(i.valor_estimado_centavos)}</b></div>`).join("")
      +(a.alertas.length?`<h2>Alertas do álbum</h2>`+
        a.alertas.map(t=>`<div class="alerta">⚠ ${t}</div>`).join(""):"");
  } else if(aba==="Duplicatas"){
    $("conteudo").innerHTML=`<h2>Duplicatas para troca</h2>`+(a.duplicatas.length
      ?a.duplicatas.map(d=>`<div class="linha"><span>${d.nome}<br><small>${d.serie}</small></span>
         <b>${d.pecas} exemplares · ${d.extras} extra(s) · ${reais(d.valor_extras_centavos)}</b></div>`).join("")
      :"<p>nenhuma duplicata — cada peça é única no álbum.</p>")
      +`<p><small>valor dos extras calculado proporcionalmente ao valor que você informou.</small></p>`;
  } else {
    $("conteudo").innerHTML=`<h2>Guardar nova peça no bolso</h2>
      <label>nome</label><input id="f-nome" placeholder="ex.: Olho de boi 90 réis">
      <label>série</label><input id="f-serie" value="${dados.analise.series[0].nome}">
      <label>ano</label><input id="f-ano" type="number" placeholder="1843">
      <label>conservação</label><select id="f-cons">
        <option>excelente</option><option selected>boa</option>
        <option>regular</option><option>ruim</option></select>
      <label>raridade registrada</label><select id="f-rar">
        <option>comum</option><option>incomum</option><option selected>rara</option>
        <option>muito rara</option><option>raríssima</option></select>
      <label>valor estimado informado por você (R$, opcional)</label>
      <input id="f-valor" type="number" step="0.01" placeholder="deixe vazio se não souber">
      <label>quantidade</label><input id="f-qtd" type="number" value="1" min="1">
      <button class="acao" id="guardar">Guardar e recalcular</button>
      <p><small>o cálculo roda nesta máquina (POST /api/acervo); nada é enviado para fora.</small></p>`;
    $("guardar").onclick=async()=>{
      const valor=$("f-valor").value;
      const novo={nome:$("f-nome").value||"peça sem nome",serie:$("f-serie").value,
        ano:$("f-ano").value?Number($("f-ano").value):null,
        conservacao:$("f-cons").value,raridade:$("f-rar").value,
        valor_estimado_centavos:valor?Math.round(Number(valor)*100):null,
        quantidade:Number($("f-qtd").value)||1};
      const corpo={colecionador:a.colecionador,
        series:a.series.map(s=>({nome:s.nome,
          esperados:[...dados.itens.filter(i=>i.serie===s.nome).map(i=>i.nome),
                     ...s.faltantes]})),
        itens:[...dados.itens,novo]};
      const r=await (await fetch("/api/acervo",{method:"POST",
        headers:{"Content-Type":"application/json"},
        body:JSON.stringify(corpo)})).json();
      dados.itens=corpo.itens; dados.analise=r; sel=novo;
      montarBolsos(); aba="Lupa"; montarAbas(); mostrar();
    };
  }
}
carregar();
</script></body></html>
"##;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        404 => "404 Not Found",
        _ => "400 Bad Request",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara592\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/acervo") => {
            match json::analisar(corpo).and_then(|v| acervo_do_json(&v)) {
                Ok(acervo) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &analisar(&acervo).json(),
                ),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 592 Colecionismo em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
