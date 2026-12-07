//! Desenho do texto rolando — usado tanto na tela do apresentador quanto na
//! prévia da tela do operador.
//!
//! A posição da rolagem é guardada em **"em"** (múltiplos do tamanho da
//! letra), não em pixels. Como a prévia do operador é a mesma tela do
//! apresentador em escala menor (mesma proporção, letra proporcionalmente
//! menor), a quebra de linhas é idêntica nas duas e o operador vê exatamente
//! a mesma linha que o apresentador está lendo.

use crate::config::{Alinhamento, Settings};
use egui::epaint::{Mesh, TessellationOptions, Tessellator, TextShape};
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, FontFamily, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, Ui};
use sintonia_roteiro::{Roteiro, Tipo, trechos_destaque};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

/// Texto espelhado já transformado em triângulos, por bloco de texto: refazer
/// isso a cada quadro pesava em computadores simples. A chave é o próprio
/// texto diagramado (o egui reaproveita o mesmo enquanto nada muda).
type ChaveMalha = (usize, [u8; 4], u32, [usize; 2]);
thread_local! {
    static MALHAS: RefCell<HashMap<ChaveMalha, (Arc<Galley>, Mesh)>> = RefCell::new(HashMap::new());
}

/// Posições calculadas no último desenho (em "em", a partir do começo do texto).
#[derive(Clone, Debug, Default)]
pub struct Medidas {
    /// Onde começa cada bloco.
    pub topos_em: Vec<f32>,
    /// Altura total do texto.
    pub total_em: f32,
}

impl Medidas {
    /// Índice do bloco que está na linha de leitura.
    pub fn bloco_atual(&self, rolagem_em: f32) -> Option<usize> {
        if self.topos_em.is_empty() {
            return None;
        }
        Some(
            self.topos_em
                .iter()
                .rposition(|&t| t <= rolagem_em + 0.01)
                .unwrap_or(0),
        )
    }
}

pub fn cor(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Espelhamento (para o vidro do teleprompter, que inverte a imagem do monitor).
#[derive(Clone, Copy)]
pub struct Espelho {
    pub rect: Rect,
    pub horizontal: bool,
    pub vertical: bool,
}

impl Espelho {
    pub fn nenhum(rect: Rect) -> Self {
        Self {
            rect,
            horizontal: false,
            vertical: false,
        }
    }

    pub fn ponto(&self, p: Pos2) -> Pos2 {
        Pos2::new(
            if self.horizontal {
                self.rect.left() + self.rect.right() - p.x
            } else {
                p.x
            },
            if self.vertical {
                self.rect.top() + self.rect.bottom() - p.y
            } else {
                p.y
            },
        )
    }

    /// Desenha um bloco de texto já diagramado, espelhando se preciso.
    /// Desenha um bloco de texto do teleprompter.
    ///
    /// Sempre por uma malha própria (e não pelo desenho normal do egui) por dois
    /// motivos: (1) o egui não sabe desenhar texto invertido — invertemos os
    /// vértices; (2) o texto que rola fica em frações de pixel e anda liso, sem
    /// "degraus", enquanto o resto da interface continua alinhado ao pixel e
    /// nítido (desligar isso no programa todo deixava os menus embaçados).
    pub fn texto(&self, ui: &Ui, painter: &Painter, pos: Pos2, galley: Arc<Galley>, cor: Color32) {
        let ctx = ui.ctx();
        let tamanho_atlas = ctx.fonts(|f| f.font_image_size());
        let ppp = ctx.pixels_per_point();
        let chave = (
            Arc::as_ptr(&galley) as usize,
            cor.to_array(),
            ppp.to_bits(),
            tamanho_atlas,
        );
        let mut mesh = MALHAS.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() > 400 {
                m.clear();
            }
            m.entry(chave)
                .or_insert_with(|| {
                    let opcoes = TessellationOptions {
                        round_text_to_pixels: false,
                        ..Default::default()
                    };
                    let mut tess = Tessellator::new(ppp, opcoes, tamanho_atlas, vec![]);
                    let mut malha = Mesh::default();
                    tess.tessellate_text(
                        &TextShape::new(Pos2::ZERO, galley.clone(), cor),
                        &mut malha,
                    );
                    // Guarda o Arc junto: enquanto estiver aqui, o endereço não é reaproveitado.
                    (galley, malha)
                })
                .1
                .clone()
        });
        let desloca = pos.to_vec2();
        for v in &mut mesh.vertices {
            v.pos = self.ponto(v.pos + desloca);
        }
        painter.add(Shape::mesh(mesh));
    }

    /// Retângulo cheio, espelhado se preciso.
    pub fn retangulo(&self, painter: &Painter, r: Rect, cor: Color32) {
        painter.rect_filled(
            Rect::from_two_pos(self.ponto(r.min), self.ponto(r.max)),
            0.0,
            cor,
        );
    }

    pub fn triangulo(&self, painter: &Painter, pts: [Pos2; 3], cor: Color32) {
        painter.add(Shape::convex_polygon(
            pts.iter().map(|p| self.ponto(*p)).collect(),
            cor,
            Stroke::NONE,
        ));
    }
}

fn job(
    texto: String,
    fonte: FontId,
    cor: Color32,
    entrelinha: f32,
    largura: f32,
    centro: bool,
) -> LayoutJob {
    let altura_linha = fonte.size * entrelinha;
    let mut job = LayoutJob::single_section(
        texto,
        TextFormat {
            font_id: fonte,
            color: cor,
            line_height: Some(altura_linha),
            ..Default::default()
        },
    );
    job.wrap.max_width = largura;
    if centro {
        job.halign = Align::Center;
    }
    job
}

/// Intervalo comercial: faixa na cor dos títulos, de ponta a ponta da tela,
/// com "INTERVALO" à esquerda, a duração à direita e "VOLTA NO BLOCO N" embaixo
/// (texto na cor do fundo). Devolve a altura ocupada.
#[allow(clippy::too_many_arguments)]
fn faixa_intervalo(
    ui: &Ui,
    painter: &Painter,
    espelho: &Espelho,
    rect: Rect,
    margem: f32,
    y: f32,
    px: f32,
    seg: &sintonia_roteiro::Segmento,
    familia: &FontFamily,
    cfg: &Settings,
) -> f32 {
    let fundo = cor(cfg.cor_titulo);
    let texto = cor(cfg.cor_fundo);
    // "INTERVALO — volta no bloco 2" → "INTERVALO" e "VOLTA NO BLOCO 2".
    let (principal, detalhe) = match seg.titulo.split_once(" — ") {
        Some((a, b)) => (a.trim().to_uppercase(), b.trim().to_uppercase()),
        None => (seg.titulo.trim().to_uppercase(), String::new()),
    };
    let principal = if principal.is_empty() {
        "INTERVALO".to_string()
    } else {
        principal
    };
    let largura = (rect.width() - 2.0 * margem).max(px * 3.0);
    let folga = px * 0.22;
    let g_dur = (!seg.duracao.trim().is_empty()).then(|| {
        painter.layout_no_wrap(
            seg.duracao.trim().to_string(),
            FontId::monospace(px * 0.8),
            texto,
        )
    });
    let largura_dur = g_dur.as_ref().map_or(0.0, |g| g.size().x + px * 0.5);
    let g_principal = painter.layout_job(job(
        principal,
        FontId::new(px * 0.8, familia.clone()),
        texto,
        1.1,
        (largura - largura_dur).max(px * 2.0),
        false,
    ));
    let g_detalhe = (!detalhe.is_empty()).then(|| {
        painter.layout_job(job(
            detalhe,
            FontId::new(px * 0.38, familia.clone()),
            texto,
            1.1,
            largura,
            false,
        ))
    });
    let altura = folga * 2.0
        + g_principal.size().y
        + g_detalhe.as_ref().map_or(0.0, |g| g.size().y + px * 0.05);
    if y + altura >= rect.top() && y <= rect.bottom() {
        let faixa =
            Rect::from_min_size(Pos2::new(rect.left(), y), egui::vec2(rect.width(), altura));
        espelho.retangulo(painter, faixa, fundo);
        let mut ty = y + folga;
        let h_principal = g_principal.size().y;
        if let Some(g) = g_dur {
            let gx = rect.left() + margem + largura - g.size().x;
            let gy = ty + (h_principal - g.size().y) / 2.0;
            espelho.texto(ui, painter, Pos2::new(gx, gy), g, texto);
        }
        espelho.texto(
            ui,
            painter,
            Pos2::new(rect.left() + margem, ty),
            g_principal,
            texto,
        );
        ty += h_principal + px * 0.05;
        if let Some(g) = g_detalhe {
            espelho.texto(ui, painter, Pos2::new(rect.left() + margem, ty), g, texto);
        }
    }
    altura + px * 0.25
}

/// Desenha o roteiro dentro de `rect`.
///
/// `escala` = 1.0 na tela do apresentador; na prévia, a razão entre a largura
/// da prévia e a largura da tela do apresentador.
#[allow(clippy::too_many_arguments)]
pub fn desenhar(
    ui: &Ui,
    rect: Rect,
    roteiro: &Roteiro,
    cfg: &Settings,
    familia: &FontFamily,
    rolagem_em: f32,
    escala: f32,
    espelho: Espelho,
) -> Medidas {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, cor(cfg.cor_fundo));

    let px = (cfg.font_size * escala).max(4.0);
    let margem = rect.width() * cfg.margem_pct.clamp(0.0, 40.0) / 100.0;
    let largura = (rect.width() - 2.0 * margem).max(px * 3.0);
    let centro = cfg.alinhamento == Alinhamento::Centro;
    let x = if centro {
        rect.left() + margem + largura / 2.0
    } else {
        rect.left() + margem
    };
    let y_marcador = rect.top() + rect.height() * cfg.marcador_pct.clamp(0.0, 90.0) / 100.0;
    let inicio = y_marcador - rolagem_em * px;

    let fonte = FontId::new(px, familia.clone());
    let fonte_titulo = FontId::new(px * 0.55, familia.clone());
    let cor_texto = cor(cfg.cor_texto);
    let cor_titulo = cor(cfg.cor_titulo);

    let mut medidas = Medidas::default();
    let mut y = inicio;
    // Faixas de intervalo (topo, base), para a seta de leitura não sumir nelas.
    let mut faixas: Vec<(f32, f32)> = Vec::new();
    for seg in &roteiro.segmentos {
        medidas.topos_em.push((y - inicio) / px);

        if seg.tipo == Tipo::Intervalo {
            let topo = y;
            y += faixa_intervalo(
                ui, &painter, &espelho, rect, margem, y, px, seg, familia, cfg,
            );
            faixas.push((topo, y));
        }
        let titulo = if seg.tipo == Tipo::Intervalo {
            None
        } else if cfg.mostrar_titulos && !seg.titulo.trim().is_empty() {
            Some(seg.titulo.trim().to_string())
        } else {
            None
        };
        if let Some(t) = titulo {
            let g = painter.layout_job(job(
                t,
                fonte_titulo.clone(),
                cor_titulo,
                1.2,
                largura,
                centro,
            ));
            let gx = x;
            let h = g.size().y;
            if y + h >= rect.top() && y <= rect.bottom() {
                espelho.texto(ui, &painter, Pos2::new(gx, y), g, cor_titulo);
            }
            y += h + px * 0.25;
        }

        if !seg.texto.trim().is_empty() {
            let mut j = job(
                String::new(),
                fonte.clone(),
                cor_texto,
                cfg.entrelinha,
                largura,
                centro,
            );
            j.sections.clear();
            for (trecho, destaque) in trechos_destaque(&seg.texto) {
                let trecho = if cfg.caixa_alta {
                    trecho.to_uppercase()
                } else {
                    trecho
                };
                let cor_trecho = if destaque {
                    cor(cfg.cor_destaque)
                } else {
                    cor_texto
                };
                j.append(
                    &trecho,
                    0.0,
                    TextFormat {
                        font_id: fonte.clone(),
                        color: cor_trecho,
                        line_height: Some(px * cfg.entrelinha),
                        ..Default::default()
                    },
                );
            }
            let g = painter.layout_job(j);
            let h = g.size().y;
            if y + h >= rect.top() && y <= rect.bottom() {
                espelho.texto(ui, &painter, Pos2::new(x, y), g, cor_texto);
            }
            y += h;
        }
        y += px * 1.2;
    }
    medidas.total_em = ((y - inicio) / px).max(0.0);

    if cfg.mostrar_marcador {
        // Seta no meio da primeira linha que está sendo lida.
        let meio = y_marcador + px * cfg.entrelinha * 0.5;
        let tam = (px * 0.45).max(8.0);
        let cor_seta = if faixas.iter().any(|(a, b)| (*a..*b).contains(&meio)) {
            cor(cfg.cor_fundo)
        } else {
            cor_titulo
        };
        let l = rect.left() + 2.0;
        espelho.triangulo(
            &painter,
            [
                Pos2::new(l, meio - tam / 2.0),
                Pos2::new(l + tam * 0.9, meio),
                Pos2::new(l, meio + tam / 2.0),
            ],
            cor_seta,
        );
        // Seta igual do lado direito (o apresentador acha a linha com o canto do olho).
        let r = rect.right() - 2.0;
        espelho.triangulo(
            &painter,
            [
                Pos2::new(r, meio - tam / 2.0),
                Pos2::new(r - tam * 0.9, meio),
                Pos2::new(r, meio + tam / 2.0),
            ],
            cor_seta,
        );
    }
    medidas
}
