//! Página do ARA 123: escuro teal, vidro, neon ciano, a forma
//! geométrica grande desenhada como herói (SVG com vértices e
//! apótema). Interação: sliders de lados/tamanho/altura recalculam
//! área, perímetro e ângulo interno ao vivo, em JS local.

pub fn pagina_html() -> String {
    r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 123 · Geometria Viva</title>
<style>
  :root{--fundo:#021614;--vidro:rgba(45,212,191,.08);--borda:rgba(45,212,191,.28);
    --texto:#e6fffb;--suave:#7dd3c8;--ciano:#22d3ee;--lima:#a3e635}
  *{box-sizing:border-box} body{margin:0;font-family:"Segoe UI",system-ui,sans-serif;color:var(--texto);
    background:radial-gradient(900px 520px at 82% -10%,#064e4a 0,transparent 60%),
               radial-gradient(700px 460px at -10% 110%,#04302c 0,transparent 55%),var(--fundo);min-height:100vh}
  .wrap{max-width:1180px;margin:0 auto;padding:28px 22px 48px}
  header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
  .marca{display:flex;gap:14px;align-items:center}
  .logo{width:54px;height:54px;border-radius:16px;display:grid;place-items:center;font-weight:800;font-size:20px;
    background:linear-gradient(135deg,#0d9488,#22d3ee);color:#03211e;box-shadow:0 0 30px rgba(34,211,238,.45)}
  h1{margin:0;font-size:30px} h1 span{color:var(--ciano)}
  .sub{color:var(--suave);margin-top:3px}
  nav{display:flex;gap:8px} nav a{color:var(--suave);text-decoration:none;padding:8px 16px;border-radius:999px;
    border:1px solid var(--borda);background:var(--vidro);font-size:14px}
  nav a.ativo{color:#03211e;background:linear-gradient(90deg,#22d3ee,#a3e635);font-weight:700;border-color:transparent}
  .grade{display:grid;grid-template-columns:1.2fr 1fr;gap:18px;margin-top:22px}
  @media(max-width:900px){.grade{grid-template-columns:1fr}}
  .cartao{background:var(--vidro);border:1px solid var(--borda);border-radius:24px;padding:24px;
    backdrop-filter:blur(14px);box-shadow:0 18px 44px rgba(0,0,0,.45)}
  .palco{background:radial-gradient(circle at 50% 42%,rgba(34,211,238,.14),transparent 65%),
    repeating-linear-gradient(0deg,rgba(45,212,191,.07) 0 1px,transparent 1px 36px),
    repeating-linear-gradient(90deg,rgba(45,212,191,.07) 0 1px,transparent 1px 36px);
    border:1px solid var(--borda);border-radius:20px;display:grid;place-items:center;padding:10px}
  #forma{filter:drop-shadow(0 0 26px rgba(34,211,238,.5))}
  .nome-forma{text-align:center;font-size:26px;font-weight:800;margin-top:14px}
  .nome-forma small{display:block;color:var(--suave);font-weight:400;font-size:15px;margin-top:4px}
  .pilulas{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:18px}
  .pilula{border:1px solid var(--borda);background:transparent;color:var(--suave);border-radius:999px;
    padding:9px 18px;cursor:pointer;font-size:15px}
  .pilula.ativa{background:linear-gradient(90deg,#0d9488,#22d3ee);color:#03211e;font-weight:700;border-color:transparent}
  .controle{margin:16px 0}
  .linha-slider{display:flex;justify-content:space-between;color:var(--suave);font-size:15px}
  .linha-slider b{color:var(--texto);font-size:19px}
  input[type=range]{width:100%;accent-color:#22d3ee;height:30px}
  .metricas{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:20px}
  .metrica{background:rgba(0,0,0,.28);border:1px solid var(--borda);border-radius:18px;padding:16px}
  .metrica small{color:var(--suave);text-transform:uppercase;letter-spacing:1px;font-size:11px}
  .metrica b{display:block;font-size:38px;margin-top:2px}
  .metrica.destaque b{color:var(--lima)}
  .leitura{border-left:4px solid var(--ciano);background:rgba(34,211,238,.08);
    padding:14px 18px;border-radius:0 16px 16px 0;margin-top:18px;line-height:1.55}
  table{width:100%;border-collapse:collapse;margin-top:8px}
  th,td{text-align:left;padding:9px 6px;border-bottom:1px solid rgba(45,212,191,.16)}
  th{color:var(--suave);font-size:12px;text-transform:uppercase;letter-spacing:1px}
  td.area{font-weight:800;color:var(--ciano);font-size:18px}
  footer{color:var(--suave);margin-top:26px;font-size:13px;text-align:center}
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="marca"><div class="logo">123</div>
      <div><h1>Geometria <span>Viva</span></h1>
      <div class="sub">Formas, ângulos e medidas que você pode puxar pelos vértices</div></div>
    </div>
    <nav><a class="ativo" href="#">Laboratório</a><a href="/api/demo">API demo</a><a href="/api/health">Saúde</a></nav>
  </header>

  <div class="grade">
    <section class="cartao">
      <div class="palco">
        <svg id="forma" viewBox="0 0 460 400" width="100%" style="max-width:520px" role="img"
             aria-label="Forma geométrica desenhada"></svg>
      </div>
      <div class="nome-forma" id="nome">Hexágono regular
        <small id="subnome">6 lados · ângulo interno de 120°</small></div>
    </section>

    <section class="cartao">
      <div class="pilulas">
        <button class="pilula ativa" data-forma="poligono">Polígono</button>
        <button class="pilula" data-forma="circulo">Círculo</button>
        <button class="pilula" data-forma="retangulo">Retângulo</button>
        <button class="pilula" data-forma="triangulo">Triângulo</button>
      </div>
      <div class="controle" id="ctl-lados">
        <div class="linha-slider"><span>Lados</span><b id="lados-rotulo">6</b></div>
        <input type="range" id="lados" min="3" max="12" step="1" value="6">
      </div>
      <div class="controle">
        <div class="linha-slider"><span id="tamanho-nome">Lado</span><b id="tamanho-rotulo">4</b></div>
        <input type="range" id="tamanho" min="1" max="20" step="0.5" value="4">
      </div>
      <div class="controle" id="ctl-altura" style="display:none">
        <div class="linha-slider"><span>Altura</span><b id="altura-rotulo">5</b></div>
        <input type="range" id="altura" min="1" max="20" step="0.5" value="5">
      </div>
      <div class="metricas">
        <div class="metrica destaque"><small>Área</small><b id="area">–</b></div>
        <div class="metrica"><small>Perímetro</small><b id="perimetro">–</b></div>
        <div class="metrica"><small id="extra1-nome">Apótema</small><b id="extra1">–</b></div>
        <div class="metrica"><small id="extra2-nome">Ângulo interno</small><b id="extra2">–</b></div>
      </div>
      <div class="leitura" id="leitura"></div>
    </section>
  </div>

  <section class="cartao" style="margin-top:18px">
    <h2 style="margin-top:0">Mesma volta (perímetro 24), áreas diferentes</h2>
    <table>
      <tr><th>Forma</th><th>Área</th><th>Por que importa</th></tr>
      <tr><td>Triângulo equilátero</td><td class="area">27,71</td><td>a mais "pontuda", guarda menos</td></tr>
      <tr><td>Quadrado</td><td class="area">36</td><td>o terreno padrão</td></tr>
      <tr><td>Hexágono</td><td class="area">41,57</td><td>o favo da abelha: parede mínima, mel máximo</td></tr>
      <tr><td>Círculo</td><td class="area">45,84</td><td>campeão absoluto de área por volta</td></tr>
    </table>
  </section>

  <footer>ARA 123 · roda só em 127.0.0.1:1230 · nenhum dado sai desta máquina</footer>
</div>
<script>
let forma = "poligono";
const NOMES = {3:"Triângulo",4:"Quadrado",5:"Pentágono",6:"Hexágono",7:"Heptágono",
  8:"Octógono",9:"Eneágono",10:"Decágono",11:"Undecágono",12:"Dodecágono"};
const fmt = n => n.toLocaleString("pt-BR", {maximumFractionDigits: 2});
const $ = id => document.getElementById(id);

function desenharPoligono(lados, raioPx) {
  const cx = 230, cy = 200, pontos = [];
  for (let i = 0; i < lados; i++) {
    const a = -Math.PI / 2 + 2 * Math.PI * i / lados;
    pontos.push([cx + raioPx * Math.cos(a), cy + raioPx * Math.sin(a)]);
  }
  const apotemaPx = raioPx * Math.cos(Math.PI / lados);
  const meio = [(pontos[0][0] + pontos[1][0]) / 2, (pontos[0][1] + pontos[1][1]) / 2];
  let svg = '<polygon points="' + pontos.map(p => p[0].toFixed(1) + "," + p[1].toFixed(1)).join(" ") +
    '" fill="rgba(34,211,238,.22)" stroke="#22d3ee" stroke-width="4" stroke-linejoin="round"/>';
  svg += '<line x1="' + cx + '" y1="' + cy + '" x2="' + meio[0] + '" y2="' + meio[1] +
    '" stroke="#a3e635" stroke-width="2.5" stroke-dasharray="7 5"/>';
  svg += '<line x1="' + cx + '" y1="' + cy + '" x2="' + pontos[0][0] + '" y2="' + pontos[0][1] +
    '" stroke="#7dd3c8" stroke-width="2" stroke-dasharray="3 5"/>';
  pontos.forEach(p => svg += '<circle cx="' + p[0] + '" cy="' + p[1] + '" r="7" fill="#e6fffb" stroke="#0d9488" stroke-width="3"/>');
  svg += '<circle cx="' + cx + '" cy="' + cy + '" r="5" fill="#a3e635"/>';
  svg += '<text x="' + (cx + 12) + '" y="' + (cy - apotemaPx / 2) + '" fill="#a3e635" font-size="15">apótema</text>';
  return svg;
}

function atualizar() {
  const lados = Number($("lados").value);
  const tamanho = Number($("tamanho").value);
  const altura = Number($("altura").value);
  $("lados-rotulo").textContent = lados;
  $("tamanho-rotulo").textContent = fmt(tamanho);
  $("altura-rotulo").textContent = fmt(altura);
  $("ctl-lados").style.display = forma === "poligono" ? "" : "none";
  $("ctl-altura").style.display = forma === "retangulo" ? "" : "none";
  $("tamanho-nome").textContent =
    forma === "circulo" ? "Raio" : forma === "retangulo" ? "Base" :
    forma === "triangulo" ? "Base (isósceles, lados = base)" : "Lado";

  if (forma === "poligono") {
    const apotema = tamanho / (2 * Math.tan(Math.PI / lados));
    const area = lados * tamanho * apotema / 2;
    const angulo = (lados - 2) * 180 / lados;
    $("forma").innerHTML = desenharPoligono(lados, 158);
    $("nome").firstChild.textContent = (NOMES[lados] || "Polígono") + " regular";
    $("subnome").textContent = lados + " lados de " + fmt(tamanho) +
      " · soma dos ângulos " + fmt((lados - 2) * 180) + "°";
    $("area").textContent = fmt(area);
    $("perimetro").textContent = fmt(lados * tamanho);
    $("extra1-nome").textContent = "Apótema";
    $("extra1").textContent = fmt(apotema);
    $("extra2-nome").textContent = "Ângulo interno";
    $("extra2").textContent = fmt(angulo) + "°";
    $("leitura").textContent = "Área = perímetro × apótema ÷ 2: o polígono é um leque de " +
      lados + " triângulos iguais. Arraste os lados até 12 e veja a forma abraçar quase um círculo.";
  } else if (forma === "circulo") {
    const rPx = 60 + tamanho * 5;
    $("forma").innerHTML =
      '<circle cx="230" cy="200" r="' + rPx + '" fill="rgba(163,230,53,.16)" stroke="#a3e635" stroke-width="4"/>' +
      '<line x1="230" y1="200" x2="' + (230 + rPx) + '" y2="200" stroke="#22d3ee" stroke-width="3" stroke-dasharray="7 5"/>' +
      '<circle cx="230" cy="200" r="5" fill="#a3e635"/>' +
      '<text x="' + (230 + rPx / 2 - 16) + '" y="186" fill="#22d3ee" font-size="16">raio</text>';
    $("nome").firstChild.textContent = "Círculo";
    $("subnome").textContent = "raio " + fmt(tamanho) + " · diâmetro " + fmt(2 * tamanho);
    $("area").textContent = fmt(Math.PI * tamanho * tamanho);
    $("perimetro").textContent = fmt(2 * Math.PI * tamanho);
    $("extra1-nome").textContent = "Diâmetro";
    $("extra1").textContent = fmt(2 * tamanho);
    $("extra2-nome").textContent = "π";
    $("extra2").textContent = "3,14159…";
    $("leitura").textContent = "Dobrar o raio quadruplica a área (π·r²) e só dobra a volta (2·π·r). " +
      "Pizza grande rende mais que duas pequenas — matemática a favor do lanche.";
  } else if (forma === "retangulo") {
    const escala = 340 / Math.max(tamanho, altura, 1);
    const w = tamanho * escala, h = altura * escala;
    const x = 230 - w / 2, y = 200 - h / 2;
    $("forma").innerHTML =
      '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h +
      '" rx="6" fill="rgba(34,211,238,.2)" stroke="#22d3ee" stroke-width="4"/>' +
      '<line x1="' + x + '" y1="' + y + '" x2="' + (x + w) + '" y2="' + (y + h) +
      '" stroke="#a3e635" stroke-width="2.5" stroke-dasharray="7 5"/>' +
      '<text x="230" y="' + (y + h + 30) + '" text-anchor="middle" fill="#7dd3c8" font-size="16">base ' + fmt(tamanho) + '</text>' +
      '<text x="' + (x - 14) + '" y="206" text-anchor="end" fill="#7dd3c8" font-size="16">' + fmt(altura) + '</text>';
    $("nome").firstChild.textContent = tamanho === altura ? "Quadrado" : "Retângulo";
    $("subnome").textContent = fmt(tamanho) + " × " + fmt(altura) + " · 4 ângulos de 90°";
    $("area").textContent = fmt(tamanho * altura);
    $("perimetro").textContent = fmt(2 * (tamanho + altura));
    $("extra1-nome").textContent = "Diagonal";
    $("extra1").textContent = fmt(Math.hypot(tamanho, altura));
    $("extra2-nome").textContent = "Ângulos";
    $("extra2").textContent = "4 × 90°";
    $("leitura").textContent = "Área é base × altura: quantos quadradinhos de 1×1 cabem dentro. " +
      "A diagonal (tracejada) sai de Pitágoras.";
  } else {
    const lado = tamanho, base = tamanho;
    const h = Math.sqrt(Math.max(0.01, lado * lado - (base / 2) ** 2));
    const escala = 320 / Math.max(base, h, 1);
    const w = base * escala, hh = h * escala;
    const x0 = 230 - w / 2, yBase = 200 + hh / 2;
    $("forma").innerHTML =
      '<polygon points="' + x0 + "," + yBase + " " + (x0 + w) + "," + yBase + " 230," + (yBase - hh) +
      '" fill="rgba(34,211,238,.2)" stroke="#22d3ee" stroke-width="4" stroke-linejoin="round"/>' +
      '<line x1="230" y1="' + (yBase - hh) + '" x2="230" y2="' + yBase +
      '" stroke="#a3e635" stroke-width="2.5" stroke-dasharray="7 5"/>' +
      '<text x="242" y="206" fill="#a3e635" font-size="15">altura ' + fmt(h) + '</text>';
    $("nome").firstChild.textContent = "Triângulo equilátero";
    $("subnome").textContent = "lados de " + fmt(tamanho) + " · 3 ângulos de 60°";
    $("area").textContent = fmt(base * h / 2);
    $("perimetro").textContent = fmt(3 * tamanho);
    $("extra1-nome").textContent = "Altura";
    $("extra1").textContent = fmt(h);
    $("extra2-nome").textContent = "Ângulos";
    $("extra2").textContent = "3 × 60°";
    $("leitura").textContent = "Área = base × altura ÷ 2: o triângulo é metade de um retângulo. " +
      "E os ângulos somam sempre 180°, em qualquer triângulo.";
  }
}

document.querySelectorAll(".pilula").forEach(botao => {
  botao.onclick = () => {
    forma = botao.dataset.forma;
    document.querySelectorAll(".pilula").forEach(b => b.classList.toggle("ativa", b === botao));
    atualizar();
  };
});
["lados", "tamanho", "altura"].forEach(id => $(id).addEventListener("input", atualizar));
atualizar();
</script>
</body>
</html>
"##
    .to_string()
}
