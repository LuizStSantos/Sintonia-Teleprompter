//! Roteiro do teleprompter: uma lista de blocos (segmentos) na ordem de leitura.
//!
//! Um roteiro pode vir de:
//! - um **Espelho** do Sintonia (cada item do espelho vira um bloco: matéria,
//!   entrevistado, item manual ou passagem de bloco/intervalo);
//! - um arquivo **TXT** (linhas começando com `#` viram títulos de bloco, e
//!   `//` separa laudas — o mesmo formato do teleprompter Apotec);
//! - ou ser digitado do zero na tela do operador.

use crate::tempo::parse_duracao;
use crate::txt::{tem_separador_lauda, trocar_separador_lauda};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Materia,
    Entrevistado,
    Manual,
    Intervalo,
    Texto,
}

impl Tipo {
    /// Etiqueta curta para listas (MAT, ENT, INT...).
    pub fn sigla(self) -> &'static str {
        match self {
            Tipo::Materia => "MAT",
            Tipo::Entrevistado => "ENT",
            Tipo::Manual => "MAN",
            Tipo::Intervalo => "INT",
            Tipo::Texto => "TXT",
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Tipo::Materia => "Matéria",
            Tipo::Entrevistado => "Entrevistado",
            Tipo::Manual => "Item manual",
            Tipo::Intervalo => "Intervalo",
            Tipo::Texto => "Texto",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Segmento {
    /// `id` do item no Espelho (quando veio do Sintonia) — usado para gravar o texto de volta.
    pub item_id: Option<String>,
    pub tipo: Tipo,
    pub titulo: String,
    pub texto: String,
    pub duracao: String,
    /// Texto como veio do Sintonia, para saber se o operador alterou.
    pub texto_original: String,
}

impl Segmento {
    pub fn novo_texto(titulo: &str, texto: &str) -> Self {
        Self {
            item_id: None,
            tipo: Tipo::Texto,
            titulo: titulo.into(),
            texto: texto.into(),
            duracao: String::new(),
            texto_original: texto.into(),
        }
    }

    pub fn alterado(&self) -> bool {
        self.texto != self.texto_original
    }

    pub fn palavras(&self) -> usize {
        self.texto
            .split_whitespace()
            .filter(|p| *p != "<<" && *p != ">>")
            .count()
    }
}

#[derive(Clone, Debug, Default)]
pub enum Origem {
    #[default]
    Nenhuma,
    Arquivo(PathBuf),
    Espelho {
        id: String,
        titulo: String,
        /// Sigla do programa (ex.: "SUCA"), para o selo colorido.
        sigla: String,
        /// Cor escolhida para o programa no Sintonia (`programaCor`); sem ela,
        /// a cor automática pela sigla ([`Tom::do_programa`]).
        cor: Option<[u8; 3]>,
    },
}

#[derive(Clone, Debug, Default)]
pub struct Roteiro {
    pub origem: Origem,
    pub titulo: String,
    pub segmentos: Vec<Segmento>,
}

fn s(v: &Value, campo: &str) -> String {
    match v.get(campo) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Resumo de um espelho para a lista de escolha.
#[derive(Clone, Debug)]
pub struct EspelhoResumo {
    pub id: String,
    pub titulo: String,
    pub data: String,
    pub programa: String,
    /// Sigla do programa (ex.: "SUCA"); pode estar vazia.
    pub sigla: String,
    /// Cor da sigla escolhida na aba Programas do Sintonia (`programaCor`,
    /// "#RRGGBB"). `None` em servidores antigos ou com a cor "Automática".
    pub cor: Option<[u8; 3]>,
    /// Só o nome do programa (sem a sigla), ex.: "Sucesso no Campo".
    pub nome_programa: String,
    pub horario: String,
    pub itens: usize,
}

impl EspelhoResumo {
    pub fn de(v: &Value) -> Self {
        let programa = {
            let sigla = s(v, "programaSigla");
            let nome = s(v, "programaNome");
            if !sigla.is_empty() && !nome.is_empty() {
                format!("{nome} ({sigla})")
            } else if nome.is_empty() {
                sigla
            } else {
                nome
            }
        };
        let nome_programa = {
            let nome = s(v, "programaNome");
            if nome.trim().is_empty() {
                s(v, "programaSigla")
            } else {
                nome
            }
        };
        Self {
            id: s(v, "id"),
            titulo: s(v, "titulo"),
            data: s(v, "data"),
            programa,
            sigla: s(v, "programaSigla").trim().to_string(),
            cor: cor_hex(&s(v, "programaCor")),
            nome_programa,
            horario: s(v, "horarioPrograma"),
            itens: v.get("itens").and_then(Value::as_array).map_or(0, Vec::len),
        }
    }

    /// O título do espelho sem o "ESPELHO DO PROGRAMA:" do começo — ou nada,
    /// se só repete o nome do programa.
    pub fn titulo_extra(&self) -> Option<String> {
        let t = sem_prefixo(&self.titulo);
        (!t.is_empty() && !t.eq_ignore_ascii_case(&self.nome_programa)).then_some(t)
    }

    /// Nome para mostrar: o do programa; sem ele, o título limpo.
    pub fn nome(&self) -> String {
        if !self.nome_programa.trim().is_empty() {
            return self.nome_programa.trim().to_string();
        }
        let t = sem_prefixo(&self.titulo);
        if t.is_empty() {
            "Espelho".to_string()
        } else {
            t
        }
    }

    /// Data no formato brasileiro (dd/mm/aaaa).
    pub fn data_br(&self) -> String {
        data_br(&self.data)
    }
}

/// Cor do selo de um programa — a mesma que o Sintonia usa na lista de
/// espelhos (ex.: SCNEWS amarelo, SUCA azul).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tom {
    Azul,
    Verde,
    Ambar,
    Roxo,
    Turquesa,
}

impl Tom {
    /// Mesma conta do Sintonia (`tomDoPrograma` em `client/src/lib/espelho.js`):
    /// `h = h * 31 + código do caractere`, em 32 bits, e o resto por 5 escolhe a
    /// cor na ordem azul, verde, âmbar, roxo, turquesa. Assim a mesma sigla tem
    /// sempre a mesma cor no site e no teleprompter.
    pub fn do_programa(sigla: &str) -> Self {
        let mut h: u32 = 0;
        for c in sigla.chars() {
            // `charCodeAt(0)` do JavaScript: a primeira unidade UTF-16.
            let mut buf = [0u16; 2];
            let codigo = c.encode_utf16(&mut buf)[0];
            h = h.wrapping_mul(31).wrapping_add(u32::from(codigo));
        }
        match h % 5 {
            0 => Tom::Azul,
            1 => Tom::Verde,
            2 => Tom::Ambar,
            3 => Tom::Roxo,
            _ => Tom::Turquesa,
        }
    }
}

/// Lê uma cor "#RRGGBB" (o `programaCor` do Sintonia 1.47+). Vazio ou
/// inválido vira `None` — e o selo usa a cor automática pela sigla.
pub fn cor_hex(texto: &str) -> Option<[u8; 3]> {
    let h = texto.trim().strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// Tira o "ESPELHO DO PROGRAMA:" (título automático do Sintonia) do começo.
fn sem_prefixo(titulo: &str) -> String {
    let t = titulo.trim();
    let prefixo = "ESPELHO DO PROGRAMA:";
    match t.get(..prefixo.len()) {
        Some(inicio) if inicio.eq_ignore_ascii_case(prefixo) => {
            t[prefixo.len()..].trim().to_string()
        }
        _ => t.to_string(),
    }
}

pub fn data_br(iso: &str) -> String {
    let p: Vec<&str> = iso.split('-').collect();
    if p.len() == 3 {
        format!("{}/{}/{}", p[2], p[1], p[0])
    } else {
        iso.to_string()
    }
}

impl Roteiro {
    /// Monta o roteiro a partir de um registro da coleção `espelho` do Sintonia.
    pub fn do_espelho(esp: &Value) -> Self {
        let resumo = EspelhoResumo::de(esp);
        let mut segmentos = Vec::new();
        let mut bloco = 1;
        for item in esp
            .get("itens")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let tipo = match s(item, "tipo").as_str() {
                "materia" => Tipo::Materia,
                "entrevistado" => Tipo::Entrevistado,
                "passagem" => Tipo::Intervalo,
                _ => Tipo::Manual,
            };
            let titulo = if tipo == Tipo::Intervalo {
                bloco += 1;
                format!("INTERVALO — volta no bloco {bloco}")
            } else {
                s(item, "retranca")
            };
            let texto = s(item, "texto");
            segmentos.push(Segmento {
                item_id: Some(s(item, "id")).filter(|x| !x.is_empty()),
                tipo,
                titulo,
                texto_original: texto.clone(),
                texto,
                duracao: s(item, "duracao"),
            });
        }
        // Só o nome do programa e a data (sem "ESPELHO DO PROGRAMA:").
        let titulo = format!("{} — {}", resumo.nome(), resumo.data_br());
        Self {
            origem: Origem::Espelho {
                id: resumo.id,
                titulo: titulo.clone(),
                sigla: resumo.sigla,
                cor: resumo.cor,
            },
            titulo,
            segmentos,
        }
    }

    /// Lê um TXT. Linhas iniciadas por `#` abrem um bloco novo com aquele título;
    /// sem nenhum `#`, o arquivo inteiro vira um bloco só.
    pub fn do_txt(conteudo: &str, caminho: Option<PathBuf>) -> Self {
        let conteudo = conteudo.replace("\r\n", "\n").replace('\r', "\n");
        // "//" separa laudas (formato do Apotec). Não confunde com "http://".
        let usa_laudas = tem_separador_lauda(&conteudo);
        let conteudo = if usa_laudas {
            trocar_separador_lauda(&conteudo)
        } else {
            conteudo
        };
        let mut segmentos: Vec<Segmento> = Vec::new();
        let mut atual: Option<Segmento> = None;
        for linha in conteudo.lines() {
            if let Some(titulo) = linha.trim_start().strip_prefix('#') {
                if let Some(seg) = atual.take() {
                    segmentos.push(seg);
                }
                atual = Some(Segmento::novo_texto(
                    titulo.trim_start_matches('#').trim(),
                    "",
                ));
            } else {
                let seg = atual.get_or_insert_with(|| Segmento::novo_texto("", ""));
                if !seg.texto.is_empty() {
                    seg.texto.push('\n');
                }
                seg.texto.push_str(linha);
            }
        }
        if let Some(seg) = atual {
            segmentos.push(seg);
        }
        for seg in &mut segmentos {
            seg.texto = seg
                .texto
                .trim_matches(|c: char| c == '\n' || c == ' ')
                .to_string();
            seg.texto_original = seg.texto.clone();
        }
        if usa_laudas {
            segmentos.retain(|s| !(s.titulo.is_empty() && s.texto.is_empty()));
            for (i, seg) in segmentos.iter_mut().enumerate() {
                if seg.titulo.is_empty() {
                    seg.titulo = format!("LAUDA {}", i + 1);
                }
            }
        }
        let titulo = caminho
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Roteiro".into());
        Self {
            origem: caminho.map(Origem::Arquivo).unwrap_or_default(),
            titulo,
            segmentos,
        }
    }

    /// Gera o TXT no mesmo formato aceito por [`Roteiro::do_txt`].
    pub fn para_txt(&self) -> String {
        let mut out = String::new();
        for seg in &self.segmentos {
            if !seg.titulo.is_empty() || self.segmentos.len() > 1 {
                out.push_str("# ");
                out.push_str(&seg.titulo);
                out.push('\n');
            }
            out.push_str(&seg.texto);
            out.push_str("\n\n");
        }
        out
    }

    pub fn palavras(&self) -> usize {
        self.segmentos.iter().map(Segmento::palavras).sum()
    }

    /// Soma das durações informadas no espelho (matérias + intervalos), em segundos.
    pub fn duracao_total(&self) -> i64 {
        self.segmentos
            .iter()
            .filter_map(|s| parse_duracao(&s.duracao))
            .sum()
    }

    pub fn alterados(&self) -> usize {
        self.segmentos
            .iter()
            .filter(|s| s.alterado() && s.item_id.is_some())
            .count()
    }

    pub fn marcar_como_salvo(&mut self) {
        for seg in &mut self.segmentos {
            seg.texto_original = seg.texto.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{decodificar_txt, trechos_destaque};
    use serde_json::json;

    #[test]
    fn cor_do_programa_vem_do_sintonia() {
        let r = EspelhoResumo::de(
            &json!({"id": "1", "programaSigla": "SUCA", "programaCor": "#E05A9C"}),
        );
        assert_eq!(r.cor, Some([0xE0, 0x5A, 0x9C]));
        // Servidor antigo (sem o campo) ou cor automática: fica a cor pela sigla.
        assert_eq!(
            EspelhoResumo::de(&json!({"id": "1", "programaSigla": "SUCA"})).cor,
            None
        );
        assert_eq!(
            EspelhoResumo::de(&json!({"id": "1", "programaCor": ""})).cor,
            None
        );
        assert_eq!(cor_hex("e05a9c"), None);
        assert_eq!(cor_hex("#12345"), None);
        assert_eq!(cor_hex("#zz0000"), None);
        assert_eq!(cor_hex(" #00ff7f "), Some([0, 255, 127]));
    }

    #[test]
    fn cor_do_programa_igual_ao_sintonia() {
        // Valores conferidos com a função tomDoPrograma do Sintonia.
        assert_eq!(Tom::do_programa("SCNEWS"), Tom::Ambar);
        assert_eq!(Tom::do_programa("SUCA"), Tom::Azul);
        assert_eq!(Tom::do_programa("JC"), Tom::Verde);
        assert_eq!(Tom::do_programa(""), Tom::Azul);
        assert_eq!(Tom::do_programa("SBT"), Tom::Roxo);
        assert_eq!(Tom::do_programa("XYZ123ÁÉ"), Tom::Turquesa);
        // Sigla longa: a conta passa de 32 bits e precisa "dar a volta" igual.
        assert_eq!(Tom::do_programa("JORNAL DA MANHÃ"), Tom::Ambar);
    }

    #[test]
    fn espelho_vira_roteiro() {
        let esp = json!({
            "id": "e1", "titulo": "ESPELHO DO PROGRAMA: SUCESSO NO CAMPO", "data": "2026-11-27",
            "itens": [
                {"id": "a", "tipo": "materia", "retranca": "SAFRA", "texto": "Boa noite.", "duracao": "1:30"},
                {"id": "b", "tipo": "passagem", "duracao": "2:00"},
                {"id": "c", "tipo": "custom", "retranca": "ENCERRAMENTO", "texto": "Até amanhã."}
            ]
        });
        let r = Roteiro::do_espelho(&esp);
        assert_eq!(r.segmentos.len(), 3);
        assert_eq!(r.segmentos[0].tipo, Tipo::Materia);
        assert_eq!(r.segmentos[1].tipo, Tipo::Intervalo);
        assert_eq!(r.segmentos[2].titulo, "ENCERRAMENTO");
        assert_eq!(r.duracao_total(), 210);
        assert!(r.titulo.contains("27/11/2026"));
        assert_eq!(r.titulo, "SUCESSO NO CAMPO — 27/11/2026", "sem o prefixo");
        let com_nome = Roteiro::do_espelho(&json!({
            "titulo": "ESPELHO DO PROGRAMA: SUCESSO NO CAMPO", "programaNome": "Sucesso no Campo",
            "programaSigla": "SUCA", "data": "2026-11-27", "itens": []
        }));
        assert_eq!(com_nome.titulo, "Sucesso no Campo — 27/11/2026");
        let resumo = EspelhoResumo::de(
            &json!({"titulo": "ESPELHO DO PROGRAMA: SUCESSO NO CAMPO", "programaNome": "Sucesso no Campo"}),
        );
        assert_eq!(
            resumo.titulo_extra(),
            None,
            "título que só repete o programa não aparece"
        );
    }

    #[test]
    fn txt_ida_e_volta() {
        let r = Roteiro::do_txt("# ABERTURA\nOlá\n\n# FIM\nTchau", None);
        assert_eq!(r.segmentos.len(), 2);
        assert_eq!(r.segmentos[0].titulo, "ABERTURA");
        assert_eq!(r.segmentos[1].texto, "Tchau");
        let r2 = Roteiro::do_txt(&r.para_txt(), None);
        assert_eq!(r2.segmentos[0].texto, "Olá");
    }

    #[test]
    fn txt_sem_titulos() {
        let r = Roteiro::do_txt("linha 1\nlinha 2", None);
        assert_eq!(r.segmentos.len(), 1);
        assert_eq!(r.segmentos[0].texto, "linha 1\nlinha 2");
    }

    #[test]
    fn laudas_do_apotec() {
        let r = Roteiro::do_txt(
            "Texto da lauda 1// Texto da lauda 2 http://site.com// Lauda 3",
            None,
        );
        assert_eq!(r.segmentos.len(), 3);
        assert_eq!(r.segmentos[0].titulo, "LAUDA 1");
        assert_eq!(r.segmentos[1].texto, "Texto da lauda 2 http://site.com");
        assert_eq!(r.segmentos[2].titulo, "LAUDA 3");
    }

    #[test]
    fn destaque() {
        let t = trechos_destaque("normal\n<<\nem destaque\n>>\nfim");
        assert_eq!(
            t,
            vec![
                ("normal\n".into(), false),
                ("em destaque\n".into(), true),
                ("fim".into(), false)
            ]
        );
        let t = trechos_destaque("a <<b>> c");
        assert_eq!(
            t,
            vec![
                ("a ".into(), false),
                ("b".into(), true),
                (" c".into(), false)
            ]
        );
        assert_eq!(
            trechos_destaque("sem nada"),
            vec![("sem nada".into(), false)]
        );
    }

    #[test]
    fn latin1() {
        assert_eq!(decodificar_txt(&[0x63, 0xE7, 0xE3, 0x6F]), "cção");
        assert_eq!(decodificar_txt("ação".as_bytes()), "ação");
    }
}
