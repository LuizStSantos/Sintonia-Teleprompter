//! Janela do apresentador: o operador escolhe o monitor e ela já abre em
//! tela cheia nele (ou em janela, para testar). Também a tela cheia do operador.

use super::*;

impl App {
    /// Lê os monitores conectados (a cada 2 s: monitor ligado/desligado no meio do uso).
    pub(super) fn ler_monitores(&mut self, frame: &eframe::Frame) {
        if self
            .monitores_lidos
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.monitores_lidos = Some(Instant::now());
        let Some(janela) = frame.winit_window() else {
            return;
        };
        let principal = janela.primary_monitor();
        let do_operador = janela.current_monitor();
        self.monitores = janela
            .available_monitors()
            .enumerate()
            .map(|(i, m)| InfoMonitor {
                nome: m
                    .name()
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| format!("Monitor {}", i + 1)),
                largura: m.size().width,
                altura: m.size().height,
                principal: principal.as_ref() == Some(&m),
                do_operador: do_operador.as_ref() == Some(&m),
                escala: m.scale_factor() as f32,
            })
            .collect();
    }

    /// Ao abrir o programa: centraliza a janela do operador no monitor (antes o
    /// sistema a colocava no canto). Em telas pequenas (ex.: 1366 × 768), onde
    /// ela mal cabe, abre maximizada — respeitando a barra de tarefas.
    pub(super) fn posicionar_janela(&mut self, frame: &eframe::Frame) {
        if self.janela_posicionada {
            return;
        }
        self.janela_posicionada = true;
        let Some(janela) = frame.winit_window() else {
            return;
        };
        let Some(monitor) = janela
            .current_monitor()
            .or_else(|| janela.primary_monitor())
        else {
            return;
        };
        let (m_pos, m_tam) = (monitor.position(), monitor.size());
        let escala = monitor.scale_factor();
        let tela_pequena =
            (m_tam.width as f64 / escala) < 1500.0 || (m_tam.height as f64 / escala) < 900.0;
        if tela_pequena {
            janela.set_maximized(true);
            return;
        }
        let j = janela.outer_size();
        let x = m_pos.x + (m_tam.width as i32 - j.width as i32).max(0) / 2;
        let y = m_pos.y + (m_tam.height as i32 - j.height as i32).max(0) / 2;
        janela.set_outer_position(winit::dpi::PhysicalPosition::new(x, y));
    }

    /// Tamanho que a tela do apresentador tem (aberta) ou vai ter (fechada):
    /// a prévia usa a mesma proporção, inclusive monitor em pé (retrato).
    pub(super) fn tamanho_alvo_apresentador(&self) -> Vec2 {
        if self.apresentador_aberto {
            return self.tamanho_apresentador;
        }
        if self.cfg.tela_cheia_apresentador
            && let Some(m) = self.monitores.get(self.cfg.monitor_apresentador)
        {
            return m.tamanho_logico();
        }
        self.tamanho_apresentador
    }

    /// Monitor mais indicado para o apresentador: o primeiro que não é o do operador.
    fn monitor_sugerido(&self) -> Option<usize> {
        if self.monitores.len() < 2 {
            return None;
        }
        if let Some(escolhido) = self.monitor_escolhido()
            && !self.monitores[escolhido].do_operador
        {
            return Some(escolhido);
        }
        self.monitores.iter().position(|m| !m.do_operador)
    }

    /// Índice do monitor escolhido: pelo nome (se a ordem dos monitores mudou),
    /// senão pelo número guardado.
    pub(super) fn monitor_escolhido(&self) -> Option<usize> {
        let nome = self.cfg.monitor_apresentador_nome.trim();
        if !nome.is_empty()
            && let Some(i) = self.monitores.iter().position(|m| m.nome == nome)
        {
            return Some(i);
        }
        (self.cfg.monitor_apresentador < self.monitores.len())
            .then_some(self.cfg.monitor_apresentador)
    }

    /// Ao iniciar: com "Abrir sempre ao iniciar" ligado, abre a tela do
    /// apresentador sozinha, em tela cheia, no monitor escolhido. Não abre se
    /// esse monitor não estiver ligado ou for o mesmo da janela do operador
    /// (cobriria a tela de controle).
    pub(super) fn abrir_apresentador_ao_iniciar(&mut self) {
        if self.apresentador_automatico_feito
            || self.tela != Tela::Principal
            || self.monitores.is_empty()
        {
            return;
        }
        self.apresentador_automatico_feito = true;
        if !self.cfg.abrir_apresentador_ao_iniciar || self.apresentador_aberto {
            return;
        }
        match self.monitor_escolhido() {
            Some(i) if !self.monitores[i].do_operador => self.abrir_apresentador(Some(i)),
            _ => self.avisar(
                "Monitor do apresentador não encontrado — abra pelo menu Apresentador.",
                true,
            ),
        }
    }

    /// Abre (ou move) a tela do apresentador: `Some(monitor)` = tela cheia
    /// naquele monitor; `None` = em janela.
    pub(super) fn abrir_apresentador(&mut self, monitor: Option<usize>) {
        match monitor {
            Some(i) => {
                self.cfg.monitor_apresentador = i;
                if let Some(m) = self.monitores.get(i) {
                    self.cfg.monitor_apresentador_nome = m.nome.clone();
                }
                self.cfg.tela_cheia_apresentador = true;
                // A prévia já assume o tamanho e a orientação do monitor escolhido.
                if let Some(m) = self.monitores.get(i) {
                    self.tamanho_apresentador = m.tamanho_logico();
                }
            }
            None => self.cfg.tela_cheia_apresentador = false,
        }
        if self.apresentador_aberto {
            // Fecha neste quadro e reabre no próximo, já no monitor novo.
            self.apresentador_aberto = false;
            self.reabrir_apresentador = true;
        } else {
            self.apresentador_aberto = true;
        }
    }

    /// Botão "Abrir/Fechar tela do apresentador": abre direto no monitor indicado.
    pub(super) fn alternar_apresentador(&mut self) {
        if self.apresentador_aberto {
            self.apresentador_aberto = false;
        } else {
            self.abrir_apresentador(self.monitor_sugerido());
        }
    }

    pub(super) fn alternar_tela_cheia_operador(&mut self, ctx: &egui::Context) {
        let cheia = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!cheia));
    }

    /// Escolha do monitor do apresentador: um botão por monitor conectado.
    pub(super) fn seletor_monitor(&mut self, ui: &mut Ui) {
        let p = self.p();
        if self.monitores.is_empty() {
            ui.label(
                RichText::new("Não foi possível listar os monitores.").color(p.texto_mais_fraco),
            );
        }
        let mut escolha: Option<Option<usize>> = None;
        let mut ao_iniciar: Option<usize> = None;
        let sempre_em = self
            .cfg
            .abrir_apresentador_ao_iniciar
            .then(|| self.monitor_escolhido())
            .flatten();
        for (i, m) in self.monitores.iter().enumerate() {
            let marcado = sempre_em == Some(i);
            let mut caixa = Rect::NOTHING;
            let ativo = self.apresentador_aberto
                && self.cfg.tela_cheia_apresentador
                && self.cfg.monitor_apresentador == i;
            let mut detalhes = vec![format!("{} × {}", m.largura, m.altura)];
            if m.do_operador {
                detalhes.push("onde está esta janela".into());
            } else if m.principal {
                detalhes.push("principal".into());
            }
            let resp = egui::Frame::new()
                .fill(if ativo {
                    p.vermelho.gamma_multiply(0.15)
                } else {
                    p.panel_2
                })
                .stroke(egui::Stroke::new(
                    1.0,
                    if ativo { p.vermelho } else { p.borda },
                ))
                .corner_radius(8.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (q, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                        icones::desenhar(
                            ui,
                            q,
                            Icone::Monitor,
                            if ativo { p.vermelho } else { p.texto_fraco },
                        );
                        // Caixinha "abrir sempre neste monitor ao iniciar", à direita.
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                            caixa = r;
                            let quadro = r.shrink(2.0);
                            ui.painter().rect(
                                quadro,
                                4.0,
                                if marcado { p.vermelho } else { p.panel },
                                egui::Stroke::new(
                                    1.5,
                                    if marcado {
                                        p.vermelho
                                    } else {
                                        p.texto_mais_fraco
                                    },
                                ),
                                egui::StrokeKind::Inside,
                            );
                            if marcado {
                                let c = quadro.center();
                                let s = quadro.width();
                                ui.painter().add(egui::Shape::line(
                                    vec![
                                        c + Vec2::new(-0.28 * s, 0.0),
                                        c + Vec2::new(-0.08 * s, 0.22 * s),
                                        c + Vec2::new(0.3 * s, -0.22 * s),
                                    ],
                                    egui::Stroke::new(2.2, Color32::WHITE),
                                ));
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(
                                        RichText::new(format!("Monitor {} · {}", i + 1, m.nome))
                                            .font(tema::forte(13.0))
                                            .color(p.texto),
                                    );
                                    ui.label(
                                        RichText::new(detalhes.join(" · "))
                                            .size(11.5)
                                            .color(p.texto_mais_fraco),
                                    );
                                });
                            });
                        });
                    });
                })
                .response
                .interact(Sense::click());
            let na_caixa = resp
                .hover_pos()
                .is_some_and(|pos| caixa.expand(3.0).contains(pos));
            let dica = if na_caixa {
                if marcado {
                    "Abre sempre neste monitor ao iniciar o programa. Clique para desligar."
                } else {
                    "Marque para a tela do apresentador abrir sozinha, em tela cheia, \
                     neste monitor toda vez que o programa iniciar (depois do login)."
                }
            } else if ativo {
                "No ar neste monitor"
            } else {
                "Abrir a tela do apresentador em tela cheia neste monitor"
            };
            if resp.on_hover_text(dica).clicked() {
                if na_caixa {
                    ao_iniciar = Some(i);
                } else {
                    escolha = Some(Some(i));
                }
            }
            ui.add_space(4.0);
        }
        if self.monitores.len() == 1 {
            ui.label(
                RichText::new("Só um monitor conectado: em tela cheia, a tela do apresentador cobre esta. Use Esc para sair.")
                    .size(11.5)
                    .color(p.ambar),
            );
        }
        if let Some(m) = escolha {
            self.abrir_apresentador(m);
        }
        // Caixinha: liga "abrir sempre ao iniciar" neste monitor (ou desliga, se
        // já era ele). Só um monitor fica marcado.
        if let Some(i) = ao_iniciar {
            if sempre_em == Some(i) {
                self.cfg.abrir_apresentador_ao_iniciar = false;
            } else {
                self.cfg.abrir_apresentador_ao_iniciar = true;
                self.cfg.monitor_apresentador = i;
                self.cfg.monitor_apresentador_nome = self.monitores[i].nome.clone();
            }
        }
    }

    pub(super) fn janela_apresentador(&mut self, ctx: &egui::Context) {
        if self.reabrir_apresentador {
            // Fechou num quadro; reabre neste já no monitor novo.
            self.reabrir_apresentador = false;
            self.apresentador_aberto = true;
            ctx.request_repaint();
            return;
        }
        if !self.apresentador_aberto {
            return;
        }
        let mut builder = ViewportBuilder::default()
            .with_title("Sintonia Teleprompter — Apresentador")
            .with_inner_size(if self.cfg.tela_cheia_apresentador {
                self.tamanho_alvo_apresentador()
            } else {
                Vec2::new(1280.0, 720.0)
            });
        if self.cfg.tela_cheia_apresentador {
            builder = builder
                .with_fullscreen(true)
                .with_monitor(self.cfg.monitor_apresentador);
        }
        let id = ViewportId::from_hash_of(ID_APRESENTADOR);
        ctx.show_viewport_immediate(id, builder, |ui, _classe| {
            let ctx = ui.ctx().clone();
            if ctx.input(|i| i.viewport().close_requested()) {
                self.apresentador_aberto = false;
                return;
            }
            self.atalhos(&ctx);
            let (f11, esc) = ctx.input(|i| (i.key_pressed(Key::F11), i.key_pressed(Key::Escape)));
            if f11 {
                self.cfg.tela_cheia_apresentador = !self.cfg.tela_cheia_apresentador;
            }
            if esc {
                self.cfg.tela_cheia_apresentador = false;
            }
            CentralPanel::default()
                .frame(egui::Frame::NONE.fill(cor(self.cfg.cor_fundo)))
                .show(ui, |ui| {
                    let rect = ui.max_rect();
                    self.tamanho_apresentador = rect.size();
                    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
                    let familia =
                        self.fontes
                            .familia(&ctx, &self.cfg.font_family, self.cfg.negrito);
                    let espelho = Espelho {
                        rect,
                        horizontal: self.cfg.espelhar_horizontal,
                        vertical: self.cfg.espelhar_vertical,
                    };
                    if self.so_cronometro {
                        self.desenhar_so_cronometro(ui, rect, espelho);
                        return;
                    }
                    prompter::desenhar(
                        ui,
                        rect,
                        &self.roteiro,
                        &self.cfg,
                        &familia,
                        self.rolagem_em,
                        1.0,
                        espelho,
                    );
                    self.mouse_no_texto(ui, &resp, self.cfg.espelhar_vertical);
                    if self.cfg.mostrar_relogio_apresentador {
                        self.relogio_apresentador(ui, rect, espelho);
                    }
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monitor_em_pe_e_com_escala() {
        let m = InfoMonitor {
            nome: "Teleprompter".into(),
            largura: 1080,
            altura: 1920,
            principal: false,
            do_operador: false,
            escala: 1.5,
        };
        let t = m.tamanho_logico();
        assert_eq!((t.x, t.y), (720.0, 1280.0), "retrato e escala de 150 %");
    }
}
