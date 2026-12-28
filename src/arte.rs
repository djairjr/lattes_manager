//! Produção artística/cultural: tipos do app, campos próprios e correspondência com o XML do
//! Lattes.
//!
//! O que o Lattes exporta (`Tipo`) e o que o Importar dele aceita (`Formato`) são diferentes:
//! ARTES-CENICAS, ARTES-VISUAIS e MUSICA entraram no esquema em 2011 e aparecem no XML
//! exportado, mas o Importar recusou um arquivo com ARTES-CENICAS e aceitou a mesma obra como
//! APRESENTACAO-DE-OBRA-ARTISTICA (teste de 28/12/2026). Por isso a exportação usa os
//! elementos anteriores a 2011 e põe em INFORMACOES-ADICIONAIS o que não cabe neles.
//!
//! Os nomes vêm do LMPLCurriculo.DTD e do CurriculoLattes_12_09_2022.xsd. Os campos ficam em
//! JSON na coluna `producoes.arte`.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::db::fold;

/// Campos da obra, na forma digitada (`natureza` → "Teatral"). Vazio não é guardado.
pub type Campos = BTreeMap<String, String>;

/// Os campos chegam do formulário com este prefixo ("arte_natureza").
pub const PREFIXO: &str = "arte_";

pub struct Tipo {
    /// Tipo do registro no app.
    pub nome: &'static str,
    pub elemento: &'static str,
    pub folder: &'static str,
    pub basicos: &'static str,
    pub detalhamento: &'static str,
    /// (valor no XML, rótulo no app); vazio = texto livre.
    pub naturezas: &'static [(&'static str, &'static str)],
    /// (campo no app, atributo do DETALHAMENTO).
    pub detalhes: &'static [(&'static str, &'static str)],
}

/// Tipo único das versões até a 1.5.0; vai como "Outra produção artística/cultural".
pub const TIPO_ANTIGO: &str = "Produção artística/cultural";

pub static CENICAS: Tipo = Tipo {
    nome: "Artes cênicas",
    elemento: "ARTES-CENICAS",
    folder: "5_producoes\\artistica_cultural\\artes_cenicas\\",
    basicos: "DADOS-BASICOS-DE-ARTES-CENICAS",
    detalhamento: "DETALHAMENTO-DE-ARTES-CENICAS",
    naturezas: &[
        ("AUDIOVISUAL", "Audiovisual"),
        ("CIRCENSE", "Circense"),
        ("COREOGRAFICA", "Coreográfica"),
        ("DIVERSAS", "Diversas"),
        ("OPERISTICA", "Operística"),
        ("PERFORMATICA", "Performática"),
        ("RADIALISTICA", "Radialística"),
        ("TEATRAL", "Teatral"),
        ("OUTRA", "Outra"),
    ],
    detalhes: &[
        ("tipo_evento", "TIPO-DE-EVENTO"),
        ("atividade", "ATIVIDADE-DOS-AUTORES"),
        ("data_estreia", "DATA-ESTREIA"),
        ("data_encerramento", "DATA-ENCERRAMENTO"),
        ("local_estreia", "LOCAL-DE-ESTREIA"),
        ("premiacao", "PREMIACAO"),
        ("promotora_premio", "INSTITUICAO-PROMOTORA-DO-PREMIO"),
        ("obra_ref", "OBRA-DE-REFERENCIA"),
        ("autor_ref", "AUTOR-DA-OBRA-DE-REFERENCIA"),
        ("ano_ref", "ANO-DA-OBRA-DE-REFERENCIA"),
        ("duracao", "DURACAO"),
        ("temporada", "TEMPORADA"),
        ("local", "LOCAL-DO-EVENTO"),
        ("cidade", "CIDADE-DO-EVENTO"),
        ("itinerante", "FLAG-ITINERANTE"),
    ],
};

pub static VISUAIS: Tipo = Tipo {
    nome: "Artes visuais",
    elemento: "ARTES-VISUAIS",
    folder: "5_producoes\\artistica_cultural\\artes_visuais\\",
    basicos: "DADOS-BASICOS-DE-ARTES-VISUAIS",
    detalhamento: "DETALHAMENTO-DE-ARTES-VISUAIS",
    naturezas: &[
        ("ANIMACAO", "Animação"),
        ("COMPUTACAO_GRAFICA", "Computação gráfica"),
        ("DESENHO", "Desenho"),
        ("DIVERSAS", "Diversas"),
        ("ESCULTURA", "Escultura"),
        ("FILME", "Filme"),
        ("FOTOGRAFIA", "Fotografia"),
        ("GRAVURA", "Gravura"),
        ("ILUSTRACAO", "Ilustração"),
        ("INSTALACAO", "Instalação"),
        ("INTERVENCAO_URBANA", "Intervenção urbana"),
        ("LIVRO_DE_ARTISTA", "Livro de artista"),
        ("PERFORMANCE", "Performance"),
        ("PINTURA", "Pintura"),
        ("PROGRAMACAO_VISUAL", "Programação visual"),
        ("VIDEO", "Vídeo"),
        ("WEBART", "Webart"),
        ("OUTRA", "Outra"),
    ],
    detalhes: &[
        ("premiacao", "PREMIACAO"),
        ("atividade", "ATIVIDADE-DOS-AUTORES"),
        ("local", "LOCAL-DO-EVENTO"),
        ("cidade", "CIDADE-DO-EVENTO"),
        ("temporada", "TEMPORADA"),
    ],
};

pub static MUSICA: Tipo = Tipo {
    nome: "Música",
    elemento: "MUSICA",
    folder: "5_producoes\\artistica_cultural\\musica\\",
    basicos: "DADOS-BASICOS-DA-MUSICA",
    detalhamento: "DETALHAMENTO-DA-MUSICA",
    naturezas: &[
        ("APRESENTACAO_DE_OBRA", "Apresentação de obra"),
        ("ARRANJO", "Arranjo"),
        ("AUDIOVISUAL", "Audiovisual"),
        ("COMPOSICAO", "Composição"),
        ("DIVERSAS", "Diversas"),
        ("INTERPRETACAO", "Interpretação"),
        ("PUBLICACAO_DE_PARTITURA", "Publicação de partitura"),
        ("REGISTRO_FONOGRAFICO", "Registro fonográfico"),
        ("TRILHA_SONORA", "Trilha sonora"),
        ("OUTRA", "Outra"),
    ],
    detalhes: &[
        ("tipo_evento", "TIPO-DE-EVENTO"),
        ("atividade", "ATIVIDADE-DOS-AUTORES"),
        ("formacao_instrumental", "FORMACAO-INSTRUMENTAL"),
        ("data_estreia", "DATA-ESTREIA"),
        ("data_encerramento", "DATA-ENCERRAMENTO"),
        ("local_estreia", "LOCAL-DE-ESTREIA"),
        ("premiacao", "PREMIACAO"),
        ("promotora_premio", "INSTITUICAO-PROMOTORA-DO-PREMIO"),
        ("obra_ref", "OBRA-DE-REFERENCIA"),
        ("autor_ref", "AUTOR-DA-OBRA-DE-REFERENCIA"),
        ("ano_ref", "ANO-DA-OBRA-DE-REFERENCIA"),
        ("duracao", "DURACAO"),
        ("temporada", "TEMPORADA"),
        ("local", "LOCAL-DO-EVENTO"),
        ("cidade", "CIDADE-DO-EVENTO"),
    ],
};

pub static OUTRA: Tipo = Tipo {
    nome: "Outra produção artística/cultural",
    elemento: "OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
    folder: "5_producoes\\artistica_cultural\\outras\\",
    basicos: "DADOS-BASICOS-DE-OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
    detalhamento: "DETALHAMENTO-DE-OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
    naturezas: &[],
    detalhes: &[
        ("local", "LOCAL-DO-EVENTO"),
        ("cidade", "CIDADE"),
        ("premiacao", "PREMIACAO"),
    ],
};

static TIPOS: [&Tipo; 4] = [&CENICAS, &VISUAIS, &MUSICA, &OUTRA];

/// Atributo que recebe o campo "Periódico / Evento / Instituição" do registro.
pub const PROMOTORA: &str = "INSTITUICAO-PROMOTORA-DO-EVENTO";

/// Campos presentes nos quatro tipos, em DADOS-BASICOS.
const BASICOS: &[(&str, &str)] = &[("pais", "PAIS"), ("idioma", "IDIOMA")];

/// Tipo artístico de um registro, pelo nome do tipo no app.
pub fn do_tipo(tipo: &str) -> Option<&'static Tipo> {
    let t = fold(tipo.trim());
    if t == fold(TIPO_ANTIGO) {
        return Some(&OUTRA);
    }
    TIPOS.into_iter().find(|k| fold(k.nome) == t)
}

pub fn do_elemento(elem: &str) -> Option<&'static Tipo> {
    TIPOS.into_iter().find(|k| k.elemento == elem)
}

pub fn ler(json: Option<&str>) -> Campos {
    json.and_then(|j| serde_json::from_str(j).ok())
        .unwrap_or_default()
}

pub fn para_json(c: &Campos) -> Option<String> {
    (!c.is_empty()).then(|| serde_json::to_string(c).unwrap_or_default())
}

/// Aplica os campos `arte_*` do formulário sobre os atuais: vazio apaga, ausente mantém.
pub fn aplicar(data: &Value, atual: Option<&str>) -> Option<String> {
    let mut campos = ler(atual);
    for (k, v) in data.as_object().into_iter().flatten() {
        let Some(k) = k.strip_prefix(PREFIXO) else {
            continue;
        };
        let v = match v {
            Value::String(s) => s.trim().to_string(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        if v.is_empty() {
            campos.remove(k);
        } else {
            campos.insert(k.to_string(), v);
        }
    }
    para_json(&campos)
}

/// Lê os campos de um elemento do XML do Lattes.
pub fn do_xml(
    t: &Tipo,
    basicos: &HashMap<String, String>,
    detalhes: &HashMap<String, String>,
) -> Campos {
    let mut out = Campos::new();
    if let Some(n) = basicos.get("NATUREZA").map(|s| s.trim()) {
        let rotulo = t.naturezas.iter().find(|(c, _)| *c == n).map(|(_, r)| *r);
        out.insert("natureza".into(), rotulo.unwrap_or(n).to_string());
    }
    let pares = BASICOS
        .iter()
        .map(|p| (p, basicos))
        .chain(t.detalhes.iter().map(|p| (p, detalhes)));
    for ((campo, attr), origem) in pares {
        let Some(v) = origem.get(*attr).map(|s| s.trim()) else {
            continue;
        };
        let v = if campo.starts_with("data_") {
            data(v).map_or_else(|| v.to_string(), |d| d.format("%Y-%m-%d").to_string())
        } else if *campo == "itinerante" {
            match v {
                "SIM" => "Sim".into(),
                "NAO" => "Não".into(),
                _ => String::new(),
            }
        } else {
            v.to_string()
        };
        out.insert((*campo).into(), v);
    }
    out.retain(|_, v| !v.is_empty());
    out
}

/// Data em AAAA-MM-DD (formulário), DD/MM/AAAA ou DDMMAAAA (XML do Lattes).
fn data(s: &str) -> Option<chrono::NaiveDate> {
    let s = s.trim();
    let so_digitos = s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit());
    let formatos: &[&str] = if so_digitos {
        &["%d%m%Y"]
    } else {
        &["%Y-%m-%d", "%d/%m/%Y"]
    };
    formatos
        .iter()
        .find_map(|f| chrono::NaiveDate::parse_from_str(s, f).ok())
}

/// Elemento de produção artística que o Importar do Lattes aceita.
pub struct Formato {
    pub elemento: &'static str,
    pub basicos: &'static str,
    pub detalhamento: &'static str,
    /// Naturezas que têm código próprio aqui: (rótulo no app, código). As demais saem "OUTRA".
    naturezas: &'static [(&'static str, &'static str)],
    natureza_livre: bool,
    tem_idioma: bool,
    /// Valores de TIPO-DE-EVENTO; vazio = o elemento não tem esse atributo.
    eventos: &'static [&'static str],
    tem_atividade: bool,
    promotora: Option<&'static str>,
    /// (campo no app, atributo), só os de texto livre e a duração.
    detalhes: &'static [(&'static str, &'static str)],
}

static APRESENTACAO: Formato = Formato {
    elemento: "APRESENTACAO-DE-OBRA-ARTISTICA",
    basicos: "DADOS-BASICOS-DA-APRESENTACAO-DE-OBRA-ARTISTICA",
    detalhamento: "DETALHAMENTO-DA-APRESENTACAO-DE-OBRA-ARTISTICA",
    naturezas: &[("Teatral", "TEATRAL"), ("Coreográfica", "COREOGRAFICA")],
    natureza_livre: false,
    tem_idioma: true,
    eventos: &[
        "CONCERTO", "CONCURSO", "FESTIVAL", "GRAVACAO", "RECITAL", "OUTRO",
    ],
    tem_atividade: true,
    promotora: Some("INSTITUICAO-PROMOTORA-DO-EVENTO"),
    detalhes: &[
        ("premiacao", "PREMIACAO"),
        ("obra_ref", "OBRA-DE-REFERENCIA"),
        ("autor_ref", "AUTOR-DA-OBRA-DE-REFERENCIA"),
        ("ano_ref", "ANO-DA-OBRA-DE-REFERENCIA"),
        ("duracao", "DURACAO-EM-MINUTOS"),
        ("local", "LOCAL-DO-EVENTO"),
        ("cidade", "CIDADE"),
    ],
};

/// Como `APRESENTACAO`, para os registros de Música que não têm elemento próprio.
static APRESENTACAO_MUSICAL: Formato = Formato {
    naturezas: &[
        ("Apresentação de obra", "MUSICAL"),
        ("Interpretação", "MUSICAL"),
        ("Registro fonográfico", "MUSICAL"),
        ("Audiovisual", "MUSICAL"),
        ("Diversas", "MUSICAL"),
        ("Outra", "MUSICAL"),
    ],
    ..APRESENTACAO
};

static ARRANJO: Formato = Formato {
    elemento: "ARRANJO-MUSICAL",
    basicos: "DADOS-BASICOS-DO-ARRANJO-MUSICAL",
    detalhamento: "DETALHAMENTO-DO-ARRANJO-MUSICAL",
    naturezas: &[],
    natureza_livre: false,
    tem_idioma: false,
    eventos: &[],
    tem_atividade: false,
    promotora: None,
    detalhes: &[
        ("autor_ref", "AUTOR-DA-OBRA-DE-REFERENCIA"),
        ("ano_ref", "ANO-DA-OBRA-DE-REFERENCIA"),
        ("formacao_instrumental", "FORMACAO-INSTRUMENTAL"),
        ("premiacao", "PREMIACAO"),
    ],
};

static COMPOSICAO: Formato = Formato {
    elemento: "COMPOSICAO-MUSICAL",
    basicos: "DADOS-BASICOS-DA-COMPOSICAO-MUSICAL",
    detalhamento: "DETALHAMENTO-DA-COMPOSICAO-MUSICAL",
    tem_idioma: true,
    detalhes: &[
        ("formacao_instrumental", "FORMACAO-INSTRUMENTAL"),
        ("premiacao", "PREMIACAO"),
    ],
    ..ARRANJO
};

static OBRA_VISUAL: Formato = Formato {
    elemento: "OBRA-DE-ARTES-VISUAIS",
    basicos: "DADOS-BASICOS-DA-OBRA-DE-ARTES-VISUAIS",
    detalhamento: "DETALHAMENTO-DA-OBRA-DE-ARTES-VISUAIS",
    naturezas: &[
        ("Desenho", "DESENHO"),
        ("Escultura", "ESCULTURA"),
        ("Filme", "CINEMA"),
        ("Fotografia", "FOTOGRAFIA"),
        ("Gravura", "GRAVURA"),
        ("Instalação", "INSTALACAO"),
        ("Pintura", "PINTURA"),
        ("Vídeo", "VIDEO"),
    ],
    natureza_livre: false,
    tem_idioma: true,
    eventos: &[
        "APRESENTACAO",
        "CONCURSO",
        "CRIACAO",
        "EXPOSICAO",
        "FESTIVAL",
        "OUTRO",
    ],
    tem_atividade: false,
    promotora: Some("INSTITUICAO-PROMOTORA"),
    detalhes: &[("premiacao", "PREMIACAO")],
};

static OUTRA_PRODUCAO: Formato = Formato {
    elemento: "OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
    basicos: "DADOS-BASICOS-DE-OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
    detalhamento: "DETALHAMENTO-DE-OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
    naturezas: &[],
    natureza_livre: true,
    tem_idioma: true,
    eventos: &[],
    tem_atividade: false,
    promotora: Some("INSTITUICAO-PROMOTORA-DO-EVENTO"),
    detalhes: &[
        ("local", "LOCAL-DO-EVENTO"),
        ("cidade", "CIDADE"),
        ("premiacao", "PREMIACAO"),
    ],
};

static SONOPLASTIA: Formato = Formato {
    elemento: "SONOPLASTIA",
    basicos: "DADOS-BASICOS-DE-SONOPLASTIA",
    detalhamento: "DETALHAMENTO-DE-SONOPLASTIA",
    detalhes: &[("premiacao", "PREMIACAO")],
    ..ARRANJO
};

/// Em que elemento a obra vai para o Importar.
pub fn formato(t: &Tipo, c: &Campos) -> &'static Formato {
    match t.elemento {
        "ARTES-CENICAS" => &APRESENTACAO,
        "ARTES-VISUAIS" => &OBRA_VISUAL,
        "MUSICA" => match fold(c.get("natureza").map_or("", |s| s.trim())).as_str() {
            "arranjo" => &ARRANJO,
            "composicao" | "publicacao de partitura" => &COMPOSICAO,
            "trilha sonora" => &SONOPLASTIA,
            _ => &APRESENTACAO_MUSICAL,
        },
        _ => &OUTRA_PRODUCAO,
    }
}

/// Nome dos campos em INFORMACOES-ADICIONAIS, na ordem em que saem.
const ROTULOS: &[(&str, &str)] = &[
    ("natureza", "Natureza"),
    ("atividade", "Função"),
    ("tipo_evento", "Tipo de evento"),
    ("data_estreia", "Estreia"),
    ("local_estreia", "Local de estreia"),
    ("data_encerramento", "Encerramento"),
    ("temporada", "Temporada"),
    ("local", "Local"),
    ("cidade", "Cidade"),
    ("itinerante", "Itinerante"),
    ("duracao", "Duração"),
    ("formacao_instrumental", "Formação instrumental"),
    ("premiacao", "Premiação"),
    ("promotora_premio", "Instituição promotora do prêmio"),
    ("obra_ref", "Obra de referência"),
    ("autor_ref", "Autor da obra de referência"),
    ("ano_ref", "Ano da obra de referência"),
    ("idioma", "Idioma"),
    ("promotora", "Instituição ou evento"),
];

/// Tamanho dos campos de texto longo, segundo os comentários do DTD.
const MAX_INFO: usize = 2000;

/// Funções que têm código próprio em ATIVIDADE-DOS-AUTORES: (rótulo, código).
const ATIVIDADES: &[(&str, &str)] = &[
    ("Canto", "CANTO"),
    ("Criação", "CRIACAO"),
    ("Dança", "DANCA"),
    ("Direção", "DIRECAO"),
    ("Encenação", "ENCENACAO"),
    ("Instrumento musical", "INSTRUMENTO_MUSICAL"),
    ("Regência", "REGENCIA"),
    ("Roteiro", "ROTEIRO"),
];

/// Código de ATIVIDADE-DOS-AUTORES e se ele diz tudo o que a função digitada diz.
fn atividade(v: &str) -> (&'static str, bool) {
    let f = fold(v);
    if let Some((_, cod)) = ATIVIDADES.iter().find(|(r, _)| fold(r) == f) {
        (cod, true)
    } else if f.contains([',', ';', '/']) || f.contains(" e ") {
        ("VARIAS", false)
    } else {
        ("OUTRA", false)
    }
}

/// Formato de um elemento anterior a 2011, para ler um XML que os tenha. O de "Outra produção"
/// fica fora: é o mesmo elemento do `Tipo`.
pub fn formato_do_elemento(elem: &str) -> Option<&'static Formato> {
    [
        &APRESENTACAO,
        &ARRANJO,
        &COMPOSICAO,
        &OBRA_VISUAL,
        &SONOPLASTIA,
    ]
    .into_iter()
    .find(|f| f.elemento == elem)
}

/// Lê uma obra de um elemento anterior a 2011: tipo no app, campos e instituição promotora.
pub fn do_formato(
    f: &'static Formato,
    basicos: &HashMap<String, String>,
    detalhes: &HashMap<String, String>,
) -> (&'static Tipo, Campos, Option<String>) {
    let ler = |m: &HashMap<String, String>, k: &str| {
        m.get(k)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "NAO_INFORMADO")
    };
    let cod = ler(basicos, "NATUREZA").unwrap_or_default();
    let (tipo, padrao) = match f.elemento {
        "ARRANJO-MUSICAL" => (&MUSICA, "Arranjo"),
        "COMPOSICAO-MUSICAL" => (&MUSICA, "Composição"),
        "SONOPLASTIA" => (&MUSICA, "Trilha sonora"),
        "OBRA-DE-ARTES-VISUAIS" => (&VISUAIS, "Outra"),
        _ if cod == "MUSICAL" => (&MUSICA, "Apresentação de obra"),
        _ => (&CENICAS, "Outra"),
    };
    let mut out = Campos::new();
    let natureza = f.naturezas.iter().find(|(_, c)| *c == cod);
    out.insert(
        "natureza".into(),
        natureza.map_or(padrao, |(r, _)| r).to_string(),
    );
    for (campo, attr) in BASICOS {
        if let Some(v) = ler(basicos, attr) {
            out.insert((*campo).into(), v);
        }
    }
    for (campo, attr) in f.detalhes {
        if let Some(v) = ler(detalhes, attr) {
            out.insert((*campo).into(), v);
        }
    }
    if let Some(v) = ler(detalhes, "TIPO-DE-EVENTO").filter(|v| v != "OUTRO") {
        out.insert("tipo_evento".into(), v);
    }
    let funcao = ler(detalhes, "ATIVIDADE-DOS-AUTORES");
    if let Some((r, _)) = ATIVIDADES
        .iter()
        .find(|(_, c)| Some(*c) == funcao.as_deref())
    {
        out.insert("atividade".into(), r.to_string());
    }
    (tipo, out, f.promotora.and_then(|a| ler(detalhes, a)))
}

/// Campos que a exportação pôs em INFORMACOES-ADICIONAIS ("Função: x. Estreia: y."). Texto que
/// não começa por um dos rótulos não é nosso e fica de fora.
pub fn do_info(info: &str) -> Campos {
    let info = info.trim();
    let mut marcas: Vec<(usize, usize, &str)> = ROTULOS
        .iter()
        .filter_map(|(campo, rotulo)| {
            let r = format!("{rotulo}: ");
            if info.starts_with(&r) {
                return Some((0, r.len(), *campo));
            }
            let r = format!(". {r}");
            info.find(&r).map(|i| (i, i + r.len(), *campo))
        })
        .collect();
    marcas.sort_unstable();
    if marcas.first().is_none_or(|m| m.0 != 0) {
        return Campos::new();
    }
    let mut out = Campos::new();
    for (i, (_, ini, campo)) in marcas.iter().enumerate() {
        let fim = marcas.get(i + 1).map_or(info.len(), |m| m.0);
        let v = info[*ini..fim].trim().trim_end_matches('.');
        let v = match data(v).filter(|_| campo.starts_with("data_")) {
            Some(d) => d.format("%Y-%m-%d").to_string(),
            None => v.to_string(),
        };
        out.insert((*campo).into(), v);
    }
    out
}

/// Uma obra pronta para o XML do Importar.
pub struct Obra {
    pub formato: &'static Formato,
    pub basicos: Vec<(&'static str, String)>,
    pub detalhes: Vec<(&'static str, String)>,
    /// O que não tem atributo próprio, em texto corrido.
    pub info: String,
}

pub fn obra(t: &Tipo, c: &Campos, promotora: &str, titulo: &str, avisos: &mut Vec<String>) -> Obra {
    let f = formato(t, c);
    let mut resto: Campos = c
        .iter()
        .map(|(k, v)| (k.clone(), v.trim().to_string()))
        .filter(|(_, v)| !v.is_empty())
        .collect();
    let mut basicos = Vec::new();
    let mut detalhes = Vec::new();

    let natureza = resto.get("natureza").cloned().unwrap_or_default();
    if f.natureza_livre {
        // texto livre, mas o Lattes exige algum valor
        let v = if natureza.is_empty() {
            "Outra"
        } else {
            &natureza
        };
        basicos.push(("NATUREZA", v.to_string()));
        resto.remove("natureza");
    } else {
        let cod = f
            .naturezas
            .iter()
            .find(|(r, _)| fold(r) == fold(&natureza))
            .map_or("OUTRA", |(_, cod)| cod);
        basicos.push(("NATUREZA", cod.to_string()));
        if fold(cod) == fold(&natureza) {
            resto.remove("natureza");
        } else if natureza.is_empty() {
            avisos.push(format!("\"{titulo}\": sem natureza; saiu como \"Outra\"."));
        }
    }
    if let Some(v) = resto.remove("pais") {
        basicos.push(("PAIS", v));
    }
    if f.tem_idioma {
        if let Some(v) = resto.remove("idioma") {
            basicos.push(("IDIOMA", v));
        }
    }
    if let Some(v) = resto.get("tipo_evento").filter(|_| !f.eventos.is_empty()) {
        match f.eventos.iter().find(|e| fold(e) == fold(v)) {
            Some(e) => {
                detalhes.push(("TIPO-DE-EVENTO", e.to_string()));
                resto.remove("tipo_evento");
            }
            None => detalhes.push(("TIPO-DE-EVENTO", "OUTRO".into())),
        }
    }
    if let Some(v) = resto.get("atividade").filter(|_| f.tem_atividade) {
        let (cod, completo) = atividade(v);
        detalhes.push(("ATIVIDADE-DOS-AUTORES", cod.into()));
        if completo {
            resto.remove("atividade");
        }
    }
    for (campo, attr) in f.detalhes {
        let Some(v) = resto.get(*campo) else { continue };
        let valor = if *campo == "duracao" {
            minutos(v)
        } else {
            Some(v.clone())
        };
        if let Some(v) = valor {
            detalhes.push((attr, v));
            resto.remove(*campo);
        }
    }
    if !promotora.trim().is_empty() {
        match f.promotora {
            Some(attr) => detalhes.push((attr, promotora.trim().to_string())),
            None => {
                resto.insert("promotora".into(), promotora.trim().to_string());
            }
        }
    }

    let mut info = ROTULOS
        .iter()
        .filter_map(|(campo, rotulo)| {
            let v = resto.get(*campo)?;
            let v = if campo.starts_with("data_") {
                data(v).map_or_else(|| v.clone(), |d| d.format("%d/%m/%Y").to_string())
            } else {
                v.clone()
            };
            Some(format!("{rotulo}: {}", v.trim_end_matches('.')))
        })
        .collect::<Vec<_>>()
        .join(". ");
    if !info.is_empty() {
        info.push('.');
    }
    if info.chars().count() > MAX_INFO {
        info = info.chars().take(MAX_INFO).collect();
        avisos.push(format!(
            "\"{titulo}\": as informações adicionais passam de {MAX_INFO} caracteres e foram cortadas."
        ));
    }
    Obra {
        formato: f,
        basicos,
        detalhes,
        info,
    }
}

/// Só os minutos: "70" ou "70 min".
fn minutos(v: &str) -> Option<String> {
    let n: String = v.chars().take_while(char::is_ascii_digit).collect();
    let resto = fold(v[n.len()..].trim());
    (!n.is_empty() && matches!(resto.as_str(), "" | "min" | "min." | "minutos")).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tipo_do_registro() {
        assert_eq!(do_tipo("Artes cênicas").unwrap().elemento, "ARTES-CENICAS");
        assert_eq!(do_tipo("ARTES CENICAS").unwrap().elemento, "ARTES-CENICAS");
        assert_eq!(do_tipo(TIPO_ANTIGO).unwrap().elemento, OUTRA.elemento);
        for t in ["Partituras musicais", "Manutenção de obra artística", ""] {
            assert!(do_tipo(t).is_none(), "{t}");
        }
    }

    #[test]
    fn formulario_mescla_e_apaga() {
        let j = aplicar(
            &json!({"titulo": "x", "arte_natureza": " Teatral ", "arte_cidade": "", "arte_duracao": 70}),
            None,
        );
        assert_eq!(
            j.as_deref(),
            Some(r#"{"duracao":"70","natureza":"Teatral"}"#)
        );
        // edição em lote: só a cidade chega, o resto fica
        let j = aplicar(&json!({"arte_cidade": "São Paulo"}), j.as_deref());
        assert_eq!(ler(j.as_deref()).len(), 3);
        // outro tipo de produção: os campos escondidos chegam nulos
        let vazio = json!({"arte_natureza": null, "arte_cidade": null, "arte_duracao": null});
        assert_eq!(aplicar(&vazio, j.as_deref()), None);
    }

    fn campos(v: &[(&str, &str)]) -> Campos {
        v.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn o_que_nao_cabe_vai_para_informacoes_adicionais() {
        let c = campos(&[
            ("natureza", "Teatral"),
            ("atividade", "Atuação e cenografia"),
            ("tipo_evento", "Temporada"),
            ("data_estreia", "2025-07-17"),
            ("data_encerramento", "agosto de 2025"),
            ("duracao", "1h10"),
            ("cidade", "São Paulo"),
        ]);
        let mut avisos = Vec::new();
        let o = obra(&CENICAS, &c, "Sesc", "Peça", &mut avisos);
        assert_eq!(o.formato.elemento, "APRESENTACAO-DE-OBRA-ARTISTICA");
        assert_eq!(o.basicos, vec![("NATUREZA", "TEATRAL".to_string())]);
        assert_eq!(
            o.detalhes,
            vec![
                ("TIPO-DE-EVENTO", "OUTRO".to_string()),
                ("ATIVIDADE-DOS-AUTORES", "VARIAS".to_string()),
                ("CIDADE", "São Paulo".to_string()),
                ("INSTITUICAO-PROMOTORA-DO-EVENTO", "Sesc".to_string()),
            ]
        );
        assert_eq!(
            o.info,
            "Função: Atuação e cenografia. Tipo de evento: Temporada. Estreia: 17/07/2025. \
             Encerramento: agosto de 2025. Duração: 1h10."
        );
        assert!(avisos.is_empty());
    }

    #[test]
    fn elemento_e_natureza_de_cada_obra() {
        let casos = [
            (
                &CENICAS,
                "Coreográfica",
                "APRESENTACAO-DE-OBRA-ARTISTICA",
                "COREOGRAFICA",
                "",
            ),
            (
                &CENICAS,
                "Audiovisual",
                "APRESENTACAO-DE-OBRA-ARTISTICA",
                "OUTRA",
                "Natureza: Audiovisual.",
            ),
            (
                &VISUAIS,
                "Instalação",
                "OBRA-DE-ARTES-VISUAIS",
                "INSTALACAO",
                "",
            ),
            (
                &VISUAIS,
                "Filme",
                "OBRA-DE-ARTES-VISUAIS",
                "CINEMA",
                "Natureza: Filme.",
            ),
            (
                &MUSICA,
                "Interpretação",
                "APRESENTACAO-DE-OBRA-ARTISTICA",
                "MUSICAL",
                "Natureza: Interpretação.",
            ),
            (
                &MUSICA,
                "Composição",
                "COMPOSICAO-MUSICAL",
                "OUTRA",
                "Natureza: Composição.",
            ),
            (
                &MUSICA,
                "Arranjo",
                "ARRANJO-MUSICAL",
                "OUTRA",
                "Natureza: Arranjo.",
            ),
            (
                &MUSICA,
                "Trilha sonora",
                "SONOPLASTIA",
                "OUTRA",
                "Natureza: Trilha sonora.",
            ),
            (
                &OUTRA,
                "Automação cênica",
                "OUTRA-PRODUCAO-ARTISTICA-CULTURAL",
                "Automação cênica",
                "",
            ),
        ];
        for (t, natureza, elemento, codigo, info) in casos {
            let o = obra(
                t,
                &campos(&[("natureza", natureza)]),
                "",
                "x",
                &mut Vec::new(),
            );
            assert_eq!(o.formato.elemento, elemento, "{natureza}");
            assert_eq!(
                o.basicos,
                vec![("NATUREZA", codigo.to_string())],
                "{natureza}"
            );
            assert_eq!(o.info, info, "{natureza}");
        }
    }

    #[test]
    fn exportar_e_ler_de_volta_mantem_os_campos() {
        let comuns = [
            ("atividade", "Atuação e cenografia"),
            ("data_estreia", "2025-07-17"),
        ];
        let casos: [(&Tipo, &[(&str, &str)]); 7] = [
            (
                &CENICAS,
                &[
                    ("natureza", "Teatral"),
                    ("duracao", "70"),
                    ("cidade", "Osasco"),
                ],
            ),
            (
                &CENICAS,
                &[("natureza", "Audiovisual"), ("itinerante", "Sim")],
            ),
            (&VISUAIS, &[("natureza", "Filme"), ("local", "Galeria")]),
            (
                &VISUAIS,
                &[
                    ("natureza", "Webart"),
                    ("temporada", "Maio a junho de 2025"),
                ],
            ),
            (
                &MUSICA,
                &[("natureza", "Interpretação"), ("pais", "Brasil")],
            ),
            (&MUSICA, &[("natureza", "Arranjo"), ("idioma", "Português")]),
            (
                &MUSICA,
                &[("natureza", "Trilha sonora"), ("local_estreia", "Teatro X")],
            ),
        ];
        for (t, proprios) in casos {
            let mut c = campos(&comuns);
            c.extend(campos(proprios));
            let o = obra(t, &c, "Grupo X", "x", &mut Vec::new());
            let mapa = |v: &[(&'static str, String)]| -> HashMap<String, String> {
                v.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
            };
            let f = formato_do_elemento(o.formato.elemento).unwrap();
            let (tipo, mut lido, promotora) = do_formato(f, &mapa(&o.basicos), &mapa(&o.detalhes));
            lido.extend(do_info(&o.info));
            let promotora = lido.remove("promotora").or(promotora);
            assert_eq!(tipo.nome, t.nome, "{c:?}");
            assert_eq!(lido, c);
            assert_eq!(promotora.as_deref(), Some("Grupo X"), "{c:?}");
        }
        assert!(do_info("Peça premiada. Local: Osasco.").is_empty());
    }
}
