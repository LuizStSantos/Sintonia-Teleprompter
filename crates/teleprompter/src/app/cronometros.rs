//! Tempos: cronômetro do programa, da entrevista, leitura estimada e a tela só cronômetro.

use super::*;

impl App {
    pub(super) fn meta_seg(&self) -> Option<i64> {
        parse_duracao(&self.meta_txt).filter(|s| *s > 0)
    }

    /// Estimativa do tempo de leitura que falta, pela posição na rolagem.
    pub(super) fn leitura_restante(&self) -> i64 {
        let total_palavras = self.roteiro.palavras() as f32;
        let fracao = if self.medidas.total_em > 0.0 {
            (self.rolagem_em / self.medidas.total_em).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let restantes = total_palavras * (1.0 - fracao);
        (restantes / self.cfg.palavras_por_minuto.max(1) as f32 * 60.0).round() as i64
    }

    pub(super) fn meta_entrevista_seg(&self) -> Option<i64> {
        if !self.cfg.entrevista_com_tempo {
            return None; // "Só rodando": conta para cima, sem limite.
        }
        parse_duracao(&self.meta_entrevista_txt).filter(|s| *s > 0)
    }

    /// Liga/desliga duas vezes por segundo (tela piscando quando o tempo estoura).
    pub(super) fn piscando(ui: &Ui) -> bool {
        ui.ctx().request_repaint_after(Duration::from_millis(100));
        (ui.input(|i| i.time) * 2.0) as i64 % 2 == 0
    }

    pub(super) fn relogio_apresentador(&self, ui: &Ui, rect: Rect, espelho: Espelho) {
        let decorrido = self.crono.decorrido().as_secs() as i64;
        let (txt, c) = match self.meta_seg() {
            Some(meta) => {
                let resta = meta - decorrido;
                let p = tema::ESCURO;
                let c = if resta < 0 {
                    p.vermelho
                } else if resta <= 60 {
                    p.ambar
                } else {
                    p.verde
                };
                (fmt_tempo(resta), c)
            }
            None => (fmt_tempo(decorrido), Color32::from_gray(220)),
        };
        let tamanho = (rect.height() * 0.06).clamp(18.0, 64.0);
        let painter = ui.painter_at(rect);
        let galley = painter.layout_no_wrap(txt, FontId::monospace(tamanho), c);
        let pos = rect.right_top() + Vec2::new(-galley.size().x - tamanho * 0.5, tamanho * 0.3);
        let fundo = Rect::from_min_size(pos, galley.size()).expand(tamanho * 0.2);
        let a = espelho.ponto(fundo.min);
        let b = espelho.ponto(fundo.max);
        // Estourou: a caixa do relógio pisca em vermelho.
        let estourou = self.meta_seg().is_some_and(|m| m - decorrido < 0);
        let (fundo_cor, c) = if estourou && Self::piscando(ui) {
            (tema::ESCURO.vermelho, Color32::WHITE)
        } else {
            (Color32::from_black_alpha(170), c)
        };
        painter.rect_filled(Rect::from_two_pos(a, b), 6.0, fundo_cor);
        let galley =
            painter.layout_no_wrap(galley.text().to_string(), FontId::monospace(tamanho), c);
        espelho.texto(ui, &painter, pos, galley, c);
    }

    /// Tela "só cronômetro": o tempo grande no meio da tela, sem o texto —
    /// para o apresentador acompanhar o tempo de uma entrevista.
    pub(super) fn desenhar_so_cronometro(&self, ui: &Ui, rect: Rect, espelho: Espelho) {
        let painter = ui.painter_at(rect);
        let p = tema::ESCURO;
        let decorrido = self.crono_entrevista.decorrido().as_secs() as i64;
        // Estourou o tempo: a tela inteira pisca em vermelho.
        let estourou = self
            .meta_entrevista_seg()
            .is_some_and(|m| m - decorrido < 0);
        let aceso = estourou && Self::piscando(ui);
        painter.rect_filled(
            rect,
            0.0,
            if aceso {
                p.vermelho
            } else {
                cor(self.cfg.cor_fundo)
            },
        );
        // Com tempo: regressivo, com a linha de baixo "FALTAM DE…" / "ESTOUROU…".
        let (grande, cor_grande, detalhe) = match self.meta_entrevista_seg() {
            Some(meta) => {
                let resta = meta - decorrido;
                let c = if resta < 0 {
                    p.vermelho
                } else if resta <= 60 {
                    p.ambar
                } else {
                    p.verde
                };
                let det = if resta < 0 {
                    format!("ESTOUROU · TOTAL {}", fmt_tempo(decorrido))
                } else {
                    format!("FALTAM · DE {}", fmt_tempo(meta))
                };
                let grande = if resta < 0 {
                    format!("+{}", fmt_tempo(-resta))
                } else {
                    fmt_tempo(resta)
                };
                (grande, c, Some(det))
            }
            None => (fmt_tempo(decorrido), cor(self.cfg.cor_texto), None),
        };
        let (cor_titulo, cor_grande) = if aceso {
            (Color32::WHITE, Color32::WHITE)
        } else {
            (cor(self.cfg.cor_titulo), cor_grande)
        };
        let h = rect.height();
        // Título escolhido pelo operador (ex.: "TEMPO DE ENTREVISTA", o nome do
        // convidado...). Vazio = sem título.
        let titulo = self.cfg.titulo_cronometro.trim().to_string();
        let linhas: Vec<(std::sync::Arc<egui::Galley>, Color32)> = [
            (!titulo.is_empty()).then(|| {
                let fonte = FontId::proportional((h * 0.07).max(12.0));
                (
                    painter.layout_no_wrap(titulo, fonte, cor_titulo),
                    cor_titulo,
                )
            }),
            Some((
                painter.layout_no_wrap(
                    grande,
                    FontId::monospace((h * 0.34).min(rect.width() * 0.2)),
                    cor_grande,
                ),
                cor_grande,
            )),
            detalhe.map(|d| {
                let fonte = FontId::proportional((h * 0.045).max(10.0));
                (painter.layout_no_wrap(d, fonte, cor_titulo), cor_titulo)
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        let total: f32 = linhas.iter().map(|(g, _)| g.size().y).sum();
        let mut y = rect.center().y - total / 2.0;
        for (g, c) in linhas {
            let pos = egui::pos2(rect.center().x - g.size().x / 2.0, y);
            y += g.size().y;
            espelho.texto(ui, &painter, pos, g, c);
        }
        if self.crono_entrevista.rodando() {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
    }

    /// Sugestão de título com o entrevistado do bloco atual (ex.: o bloco
    /// "ENTR Maria Souza" vira "ENTREVISTA: MARIA SOUZA").
    fn sugestao_entrevistado(&self) -> Option<String> {
        let seg = self
            .medidas
            .bloco_atual(self.rolagem_em)
            .and_then(|i| self.roteiro.segmentos.get(i))
            .filter(|s| s.tipo == Tipo::Entrevistado)?;
        let nome = seg.titulo.trim();
        let nome = nome
            .strip_prefix("ENTR ")
            .or_else(|| nome.strip_prefix("Entr "))
            .unwrap_or(nome)
            .trim();
        (!nome.is_empty()).then(|| format!("ENTREVISTA: {}", nome.to_uppercase()))
    }

    /// Janela para trocar o título do cronômetro: campo grande e legível,
    /// atalhos prontos e os últimos títulos usados.
    pub(super) fn janela_titulo_cronometro(&mut self, ctx: &egui::Context) {
        if !self.editando_titulo {
            return;
        }
        let p = self.p();
        let mut fechar = false;
        let mut sugestoes: Vec<(String, String)> = Vec::new(); // (rótulo, valor)
        if let Some(s) = self.sugestao_entrevistado() {
            sugestoes.push((s.clone(), s));
        }
        for t in ["TEMPO DE ENTREVISTA", "INTERVALO", "AO VIVO"] {
            if !sugestoes.iter().any(|(_, v)| v == t) {
                sugestoes.push((t.to_string(), t.to_string()));
            }
        }
        sugestoes.push(("Sem título".to_string(), String::new()));
        let recentes: Vec<String> = self
            .cfg
            .titulos_recentes
            .iter()
            .filter(|t| !sugestoes.iter().any(|(_, v)| v == *t))
            .cloned()
            .collect();

        let resp =
            egui::Modal::new(egui::Id::unique("sintonia-titulo-cronometro")).show(ctx, |ui| {
                ui.set_width(520.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Título do cronômetro")
                            .font(tema::titulo(20.0))
                            .color(p.texto),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icones::botao(ui, Icone::Fechar, 28.0)
                            .on_hover_text("Fechar (Esc)")
                            .clicked()
                        {
                            fechar = true;
                        }
                    });
                });
                ui.label(
                    RichText::new("Aparece em cima do tempo, na tela do apresentador.")
                        .color(p.texto_fraco),
                );
                ui.add_space(10.0);
                let campo = ui.add(
                    egui::TextEdit::singleline(&mut self.cfg.titulo_cronometro)
                        .font(FontId::proportional(20.0))
                        .hint_text("sem título")
                        .desired_width(f32::INFINITY)
                        .margin(egui::vec2(10.0, 8.0)),
                );
                if !campo.has_focus() && !campo.lost_focus() {
                    campo.request_focus();
                }
                if campo.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    fechar = true;
                }
                ui.add_space(12.0);
                ui.label(
                    RichText::new("ATALHOS")
                        .size(10.5)
                        .color(p.texto_mais_fraco),
                );
                ui.horizontal_wrapped(|ui| {
                    for (rotulo, valor) in &sugestoes {
                        let ativo = self.cfg.titulo_cronometro.trim() == valor.as_str();
                        if ui
                            .add(
                                egui::Button::new(RichText::new(rotulo).font(tema::forte(13.5)))
                                    .selected(ativo)
                                    .min_size(Vec2::new(0.0, 30.0)),
                            )
                            .clicked()
                        {
                            self.cfg.titulo_cronometro = valor.clone();
                            fechar = true;
                        }
                    }
                });
                if !recentes.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("USADOS POR ÚLTIMO")
                            .size(10.5)
                            .color(p.texto_mais_fraco),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for t in &recentes {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(t).size(13.5))
                                        .min_size(Vec2::new(0.0, 28.0)),
                                )
                                .clicked()
                            {
                                self.cfg.titulo_cronometro = t.clone();
                                fechar = true;
                            }
                        }
                    });
                }
                ui.add_space(14.0);
                let largura = ui.available_width();
                if ui
                    .add_sized(
                        [largura, 36.0],
                        egui::Button::new(
                            RichText::new("Pronto")
                                .font(tema::forte(15.0))
                                .color(Color32::WHITE),
                        )
                        .fill(p.vermelho),
                    )
                    .clicked()
                {
                    fechar = true;
                }
            });
        if fechar || resp.should_close() {
            self.editando_titulo = false;
            // Guarda nos recentes (sem repetir, no máximo 6).
            let t = self.cfg.titulo_cronometro.trim().to_string();
            if !t.is_empty() {
                self.cfg.titulos_recentes.retain(|r| r != &t);
                self.cfg.titulos_recentes.insert(0, t);
                self.cfg.titulos_recentes.truncate(6);
            }
        }
    }
}
