use std::thread;

use relm4::adw;
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::prelude::*;

use crate::erro::Erro;
use crate::video::VideoResumo;
use crate::{fonte, formato, player, youtube};

const ESTILO: &str = include_str!("../gui/relm4/estilo.css");
const COLUNAS: usize = 3;

/// Um chip da faixa superior.
///
/// Categorias usam a lista oficial do YouTube (custa 1 unidade de cota);
/// termos usam a busca (custa 100 unidades); sem nenhum dos dois, o chip
/// volta para as tendências gerais.
struct Chip {
    rotulo: &'static str,
    categoria: Option<&'static str>,
    termo: Option<&'static str>,
}

const CHIPS: [Chip; 12] = [
    Chip {
        rotulo: "Tudo",
        categoria: None,
        termo: None,
    },
    Chip {
        rotulo: "Notícias",
        categoria: Some("25"),
        termo: None,
    },
    Chip {
        rotulo: "Podcasts",
        categoria: None,
        termo: Some("podcast"),
    },
    Chip {
        rotulo: "Jogos",
        categoria: Some("20"),
        termo: None,
    },
    Chip {
        rotulo: "Música",
        categoria: Some("10"),
        termo: None,
    },
    Chip {
        rotulo: "Inteligência artificial",
        categoria: None,
        termo: Some("inteligência artificial"),
    },
    Chip {
        rotulo: "Mixes",
        categoria: None,
        termo: Some("mix"),
    },
    Chip {
        rotulo: "Linux",
        categoria: None,
        termo: Some("linux"),
    },
    Chip {
        rotulo: "Economia",
        categoria: None,
        termo: Some("economia"),
    },
    Chip {
        rotulo: "Hardware de computador",
        categoria: None,
        termo: Some("hardware de computador"),
    },
    Chip {
        rotulo: "Ao vivo",
        categoria: None,
        termo: Some("ao vivo"),
    },
    Chip {
        rotulo: "Psicologia",
        categoria: None,
        termo: Some("psicologia"),
    },
];

struct JanelaPrincipal {
    /// Texto que descreve a lista atual (tendências, categoria ou busca).
    cabecalho: String,
    /// Evita que uma resposta antiga sobrescreva uma busca mais recente.
    geracao: u64,
    grade: gtk::Grid,
    rolagem: gtk::ScrolledWindow,
    estado: gtk::Label,
}

struct Widgets {
    grade: gtk::Grid,
    rolagem: gtk::ScrolledWindow,
    estado: gtk::Label,
}

#[derive(Debug)]
enum Mensagem {
    Buscar(String),
    CarregarTendencias,
    CarregarCategoria {
        rotulo: String,
        categoria: &'static str,
    },
    Resultados {
        geracao: u64,
        videos: Result<Vec<VideoResumo>, Erro>,
    },
    AbrirVideo {
        url: String,
        titulo: String,
    },
    Reproducao {
        titulo: String,
        resultado: Result<(), Erro>,
    },
}

impl SimpleComponent for JanelaPrincipal {
    type Init = ();
    type Input = Mensagem;
    type Output = ();
    type Root = gtk::ApplicationWindow;
    type Widgets = ();

    fn init_root() -> Self::Root {
        gtk::ApplicationWindow::builder()
            .title("RustTube")
            .default_width(1280)
            .default_height(660)
            .decorated(false)
            .build()
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        instalar_estilo();
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);

        root.add_css_class("janela");
        let widgets = montar(&root, &sender);

        let model = JanelaPrincipal {
            cabecalho: "Em alta no Brasil".to_string(),
            geracao: 0,
            grade: widgets.grade,
            rolagem: widgets.rolagem,
            estado: widgets.estado,
        };

        sender.input(Mensagem::CarregarTendencias);

        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, mensagem: Self::Input, sender: ComponentSender<Self>) {
        match mensagem {
            Mensagem::Buscar(termo) => {
                let termo = termo.trim().to_string();

                if termo.is_empty() {
                    self.carregar_tendencias(&sender);
                } else {
                    self.carregar_busca(termo, &sender);
                }
            }
            Mensagem::CarregarTendencias => self.carregar_tendencias(&sender),
            Mensagem::CarregarCategoria { rotulo, categoria } => {
                self.carregar_categoria(rotulo, categoria, &sender);
            }
            Mensagem::Resultados { geracao, videos } => {
                if geracao != self.geracao {
                    return;
                }

                match videos {
                    Ok(videos) => self.exibir_resultados(videos, &sender),
                    Err(erro) => self.mostrar_erro("Não foi possível carregar", &erro),
                }
            }
            Mensagem::AbrirVideo { url, titulo } => {
                self.atualizar_estado(&format!("Abrindo no mpv: {titulo}"), false);

                let sender = sender.clone();
                thread::spawn(move || {
                    let resultado = player::tocar(&url);
                    sender.input(Mensagem::Reproducao { titulo, resultado });
                });
            }
            Mensagem::Reproducao { titulo, resultado } => match resultado {
                Ok(()) => self.atualizar_estado(&format!("Tocando no mpv: {titulo}"), false),
                Err(erro) => self.mostrar_erro("Falha ao tocar", &erro),
            },
        }
    }
}

impl JanelaPrincipal {
    fn carregar_tendencias(&mut self, sender: &ComponentSender<Self>) {
        self.geracao += 1;
        let geracao = self.geracao;
        self.cabecalho = "Em alta no Brasil".to_string();

        if !youtube::configurada() {
            self.limpar_grade();
            self.atualizar_estado(
                "Pesquise um termo para começar — sem a chave da API, a busca usa yt-dlp.",
                false,
            );
            return;
        }

        self.atualizar_estado("Carregando vídeos em alta no Brasil…", false);
        let sender = sender.clone();

        thread::spawn(move || {
            let videos = fonte::tendencias(fonte::LIMITE_INTERFACE)
                .inspect(|videos| fonte::preparar_miniaturas(videos));

            sender.input(Mensagem::Resultados { geracao, videos });
        });
    }

    fn carregar_busca(&mut self, termo: String, sender: &ComponentSender<Self>) {
        self.geracao += 1;
        let geracao = self.geracao;
        self.cabecalho = format!("Resultados para “{termo}”");
        self.atualizar_estado(&format!("Buscando por “{termo}”…"), false);
        let sender = sender.clone();

        thread::spawn(move || {
            let videos = fonte::buscar(&termo, fonte::LIMITE_INTERFACE)
                .inspect(|videos| fonte::preparar_miniaturas(videos));

            sender.input(Mensagem::Resultados { geracao, videos });
        });
    }

    fn carregar_categoria(
        &mut self,
        rotulo: String,
        categoria: &'static str,
        sender: &ComponentSender<Self>,
    ) {
        self.geracao += 1;
        let geracao = self.geracao;
        self.cabecalho = format!("Em alta em {rotulo}");

        if !youtube::configurada() {
            self.limpar_grade();
            self.atualizar_estado(
                "A categoria precisa da chave da API; use a busca ou configure a chave.",
                false,
            );
            return;
        }

        self.atualizar_estado(&format!("Carregando {rotulo}…"), false);
        let sender = sender.clone();

        thread::spawn(move || {
            let videos = fonte::tendencias_categoria(categoria, fonte::LIMITE_INTERFACE)
                .inspect(|videos| fonte::preparar_miniaturas(videos));

            sender.input(Mensagem::Resultados { geracao, videos });
        });
    }

    fn exibir_resultados(&mut self, videos: Vec<VideoResumo>, sender: &ComponentSender<Self>) {
        self.limpar_grade();

        if videos.is_empty() {
            self.atualizar_estado("Nenhum vídeo encontrado.", false);
            return;
        }

        let total = videos.len();
        let texto = if total == 1 {
            format!("{} · 1 vídeo", self.cabecalho)
        } else {
            format!("{} · {total} vídeos", self.cabecalho)
        };
        self.atualizar_estado(&texto, false);

        for (indice, video) in videos.iter().enumerate() {
            let cartao = montar_cartao(video, indice, sender);
            self.grade.attach(
                &cartao,
                (indice % COLUNAS) as i32,
                (indice / COLUNAS) as i32,
                1,
                1,
            );
        }

        self.grade.queue_resize();
        let rolagem = self.rolagem.clone();
        gtk::glib::idle_add_local_once(move || {
            rolagem.vadjustment().set_value(0.0);
        });
    }

    fn limpar_grade(&self) {
        while let Some(filho) = self.grade.first_child() {
            self.grade.remove(&filho);
        }
    }

    fn atualizar_estado(&self, texto: &str, erro: bool) {
        self.estado.set_text(texto);

        if erro {
            self.estado.add_css_class("erro");
        } else {
            self.estado.remove_css_class("erro");
        }
    }

    fn mostrar_erro(&self, prefixo: &str, erro: &Erro) {
        self.atualizar_estado(&format!("{prefixo}: {erro}"), true);
        eprintln!("{prefixo}: {erro}");
    }
}

/// Abre a janela principal do RustTube.
pub fn executar() -> Result<(), Erro> {
    let programa = std::env::args()
        .next()
        .unwrap_or_else(|| "rusttube".to_string());
    let app = RelmApp::new("br.rusttube.RustTube").with_args(vec![programa]);
    app.run::<JanelaPrincipal>(());
    Ok(())
}

fn instalar_estilo() {
    let provedor = gtk::CssProvider::new();
    provedor.load_from_string(ESTILO);

    if let Some(tela) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &tela,
            &provedor,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn montar(janela: &gtk::ApplicationWindow, sender: &ComponentSender<JanelaPrincipal>) -> Widgets {
    let raiz = gtk::Box::new(gtk::Orientation::Vertical, 0);

    let topo = montar_topo(janela, sender);
    let (corpo, widgets) = montar_corpo(sender);

    raiz.append(&topo);
    raiz.append(&corpo);

    janela.set_child(Some(&raiz));

    let tecla = gtk::EventControllerKey::new();
    let janela_tecla = janela.clone();
    tecla.connect_key_pressed(move |_, chave, _, _| {
        if chave == gtk::gdk::Key::Escape {
            janela_tecla.close();
            gtk::glib::Propagation::Stop
        } else {
            gtk::glib::Propagation::Proceed
        }
    });
    janela.add_controller(tecla);

    widgets
}

fn montar_topo(
    janela: &gtk::ApplicationWindow,
    sender: &ComponentSender<JanelaPrincipal>,
) -> gtk::CenterBox {
    let topo = gtk::CenterBox::new();
    topo.add_css_class("topo");

    let hamburguer = botao_icone("open-menu-symbolic", 24);
    hamburguer.set_tooltip_text(Some("Menu"));

    let marca = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    marca.set_valign(gtk::Align::Center);

    let play = gtk::Label::new(Some("▶"));
    play.add_css_class("logo-play");
    play.set_size_request(34, 24);
    play.set_halign(gtk::Align::Center);
    play.set_valign(gtk::Align::Center);

    let nome = gtk::Label::new(Some("RustTube"));
    nome.add_css_class("logo-nome");

    let br = gtk::Label::new(Some("BR"));
    br.add_css_class("logo-br");
    br.set_valign(gtk::Align::Start);

    marca.append(&play);
    marca.append(&nome);
    marca.append(&br);

    let inicio = gtk::Box::new(gtk::Orientation::Horizontal, 14);
    inicio.append(&hamburguer);
    inicio.append(&marca);
    topo.set_start_widget(Some(&inicio));

    let entrada = gtk::Entry::new();
    entrada.add_css_class("busca");
    entrada.set_has_frame(false);
    entrada.set_placeholder_text(Some("Pesquisar"));
    entrada.set_hexpand(true);
    entrada.set_width_chars(1);
    entrada.set_max_width_chars(1);
    entrada.set_valign(gtk::Align::Center);

    let atalho = botao_icone("input-keyboard-symbolic", 18);
    atalho.add_css_class("busca-atalho");
    atalho.set_tooltip_text(Some("Atalhos de teclado"));

    let acao = botao_icone("system-search-symbolic", 20);
    acao.add_css_class("busca-acao");
    acao.set_tooltip_text(Some("Pesquisar"));

    let caixa_busca = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    caixa_busca.add_css_class("caixa-busca");
    caixa_busca.set_size_request(537, 40);
    caixa_busca.set_hexpand(false);
    caixa_busca.set_overflow(gtk::Overflow::Hidden);
    caixa_busca.set_valign(gtk::Align::Center);
    caixa_busca.append(&entrada);
    caixa_busca.append(&atalho);
    caixa_busca.append(&acao);

    let microfone = botao_icone("audio-input-microphone-symbolic", 20);
    microfone.add_css_class("mic");
    microfone.set_tooltip_text(Some("Pesquisar por voz"));

    let centro = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    centro.set_valign(gtk::Align::Center);
    centro.append(&caixa_busca);
    centro.append(&microfone);
    topo.set_center_widget(Some(&centro));

    let criar = gtk::Button::new();
    criar.add_css_class("criar");
    let conteudo_criar = gtk::Box::new(gtk::Orientation::Horizontal, 7);
    conteudo_criar.set_halign(gtk::Align::Center);
    let mais = gtk::Image::from_icon_name("list-add-symbolic");
    mais.set_pixel_size(18);
    let rotulo_criar = gtk::Label::new(Some("Criar"));
    rotulo_criar.add_css_class("rotulo-criar");
    conteudo_criar.append(&mais);
    conteudo_criar.append(&rotulo_criar);
    criar.set_child(Some(&conteudo_criar));

    let sino = botao_icone("preferences-system-notifications-symbolic", 22);
    sino.set_tooltip_text(Some("Notificações"));

    let avatar = gtk::MenuButton::new();
    avatar.add_css_class("avatar-botao");
    let letra = gtk::Label::new(Some("G"));
    letra.add_css_class("avatar");
    letra.set_size_request(32, 32);
    letra.set_halign(gtk::Align::Center);
    letra.set_valign(gtk::Align::Center);
    avatar.set_child(Some(&letra));
    avatar.set_tooltip_text(Some("Conta e sair"));

    let menu = gtk::Popover::new();
    let menu_caixa = gtk::Box::new(gtk::Orientation::Vertical, 4);
    menu_caixa.set_margin_all(8);
    let atualizar = gtk::Button::with_label("Atualizar tendências");
    atualizar.add_css_class("flat");
    let sender_atualizar = sender.clone();
    atualizar.connect_clicked(move |_| sender_atualizar.input(Mensagem::CarregarTendencias));
    let sair = gtk::Button::with_label("Sair");
    sair.add_css_class("flat");
    let janela_sair = janela.clone();
    sair.connect_clicked(move |_| janela_sair.close());
    menu_caixa.append(&atualizar);
    menu_caixa.append(&sair);
    menu.set_child(Some(&menu_caixa));
    avatar.set_popover(Some(&menu));

    let fim = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    fim.set_valign(gtk::Align::Center);
    fim.append(&criar);
    fim.append(&sino);
    fim.append(&avatar);
    topo.set_end_widget(Some(&fim));

    let sender_acao = sender.clone();
    let entrada_acao = entrada.clone();
    acao.connect_clicked(move |_| {
        sender_acao.input(Mensagem::Buscar(entrada_acao.text().to_string()));
    });

    let sender_enter = sender.clone();
    entrada.connect_activate(move |campo| {
        sender_enter.input(Mensagem::Buscar(campo.text().to_string()));
    });

    topo
}

fn montar_corpo(sender: &ComponentSender<JanelaPrincipal>) -> (gtk::Box, Widgets) {
    let corpo = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    corpo.set_vexpand(true);

    corpo.append(&montar_lateral());

    let principal = gtk::Box::new(gtk::Orientation::Vertical, 0);
    principal.set_hexpand(true);

    principal.append(&montar_chips(sender));

    let conteudo = gtk::Box::new(gtk::Orientation::Vertical, 0);
    conteudo.add_css_class("conteudo");
    conteudo.set_hexpand(true);
    conteudo.set_margin_start(32);
    conteudo.set_margin_end(50);
    conteudo.set_margin_top(20);
    conteudo.set_margin_bottom(24);

    let estado = gtk::Label::new(Some("Carregando…"));
    estado.add_css_class("estado");
    estado.set_xalign(0.0);
    estado.set_wrap(true);
    estado.set_margin_bottom(14);
    conteudo.append(&estado);

    let grade = gtk::Grid::new();
    grade.set_column_spacing(16);
    grade.set_row_spacing(8);
    grade.set_column_homogeneous(true);
    grade.set_halign(gtk::Align::Fill);
    grade.set_hexpand(true);
    grade.set_valign(gtk::Align::Start);
    conteudo.append(&grade);

    let rolagem = gtk::ScrolledWindow::new();
    rolagem.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    rolagem.set_hexpand(true);
    rolagem.set_vexpand(true);
    rolagem.set_child(Some(&conteudo));

    principal.append(&rolagem);
    corpo.append(&principal);

    (
        corpo,
        Widgets {
            grade,
            rolagem,
            estado,
        },
    )
}

fn montar_lateral() -> gtk::Box {
    let lateral = gtk::Box::new(gtk::Orientation::Vertical, 4);
    lateral.add_css_class("barra-lateral");
    lateral.set_size_request(72, -1);
    lateral.set_valign(gtk::Align::Start);

    lateral.append(&item_lateral("go-home-symbolic", "Início", true));
    lateral.append(&item_lateral(
        "media-playback-start-symbolic",
        "Shorts",
        false,
    ));
    lateral.append(&item_lateral("playlist-symbolic", "Inscrições", false));
    lateral.append(&item_lateral("avatar-default-symbolic", "Você", false));

    lateral
}

fn item_lateral(icone: &str, rotulo: &str, ativo: bool) -> gtk::Button {
    let botao = gtk::Button::new();
    botao.add_css_class("lateral");
    if ativo {
        botao.add_css_class("lateral-ativo");
    }
    botao.set_cursor_from_name(Some("pointer"));

    let caixa = gtk::Box::new(gtk::Orientation::Vertical, 6);
    caixa.set_halign(gtk::Align::Center);
    caixa.set_valign(gtk::Align::Center);

    let imagem = gtk::Image::from_icon_name(icone);
    imagem.set_pixel_size(24);

    let texto = gtk::Label::new(Some(rotulo));

    caixa.append(&imagem);
    caixa.append(&texto);
    botao.set_child(Some(&caixa));

    botao
}

fn montar_chips(sender: &ComponentSender<JanelaPrincipal>) -> gtk::ScrolledWindow {
    let chips = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    chips.add_css_class("chips");
    chips.set_valign(gtk::Align::Center);

    let mut botoes = Vec::with_capacity(CHIPS.len());

    for (indice, chip) in CHIPS.iter().enumerate() {
        let botao = gtk::Button::with_label(chip.rotulo);
        botao.add_css_class("chip");
        if indice == 0 {
            botao.add_css_class("chip-ativo");
        }
        botao.set_cursor_from_name(Some("pointer"));
        chips.append(&botao);
        botoes.push(botao);
    }

    for (indice, botao) in botoes.iter().enumerate() {
        let irmaos = botoes.clone();
        let sender = sender.clone();
        let rotulo = CHIPS[indice].rotulo;
        let categoria = CHIPS[indice].categoria;
        let termo = CHIPS[indice].termo;

        botao.connect_clicked(move |este| {
            for irmao in &irmaos {
                irmao.remove_css_class("chip-ativo");
            }
            este.add_css_class("chip-ativo");

            if let Some(categoria) = categoria {
                sender.input(Mensagem::CarregarCategoria {
                    rotulo: rotulo.to_string(),
                    categoria,
                });
            } else if let Some(termo) = termo {
                sender.input(Mensagem::Buscar(termo.to_string()));
            } else {
                sender.input(Mensagem::CarregarTendencias);
            }
        });
    }

    let rolagem = gtk::ScrolledWindow::new();
    rolagem.set_policy(gtk::PolicyType::External, gtk::PolicyType::Never);
    rolagem.set_height_request(56);
    rolagem.set_child(Some(&chips));

    rolagem
}

fn montar_cartao(
    video: &VideoResumo,
    indice: usize,
    sender: &ComponentSender<JanelaPrincipal>,
) -> gtk::Box {
    let cartao = gtk::Box::new(gtk::Orientation::Vertical, 0);
    cartao.set_hexpand(true);
    cartao.set_width_request(0);
    cartao.set_cursor_from_name(Some("pointer"));

    let miniatura = gtk::Overlay::new();
    miniatura.add_css_class("miniatura");
    miniatura.set_overflow(gtk::Overflow::Hidden);
    miniatura.set_hexpand(true);
    miniatura.set_size_request(-1, 202);

    let caminho = youtube::caminho_miniatura(&video.id);

    if caminho.is_file() {
        let foto = gtk::Picture::new();
        foto.set_filename(Some(&caminho));
        foto.set_content_fit(gtk::ContentFit::Cover);
        foto.set_can_shrink(true);
        foto.set_hexpand(true);
        foto.set_halign(gtk::Align::Fill);
        foto.set_valign(gtk::Align::Fill);
        miniatura.set_child(Some(&foto));
    } else {
        let fundo = gtk::Box::new(gtk::Orientation::Vertical, 0);
        fundo.set_halign(gtk::Align::Center);
        fundo.set_valign(gtk::Align::Center);
        let texto = gtk::Label::new(Some("RustTube"));
        texto.add_css_class("logo-nome");
        fundo.append(&texto);
        miniatura.set_child(Some(&fundo));
    }

    if video.ao_vivo {
        let etiqueta = etiqueta_miniatura("AO VIVO");
        etiqueta.add_css_class("ao-vivo");
        miniatura.add_overlay(&etiqueta);
    } else if let Some(segundos) = video.duracao_segundos {
        let etiqueta = etiqueta_miniatura(&formato::duracao(Some(segundos)));
        miniatura.add_overlay(&etiqueta);
    }

    cartao.append(&miniatura);

    let info = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    info.set_margin_top(12);
    info.set_hexpand(true);

    let canal = video.canal.as_deref().unwrap_or("canal desconhecido");

    let avatar = gtk::Label::new(Some(&inicial(canal)));
    avatar.add_css_class("avatar-canal");
    avatar.add_css_class(classe_avatar(indice));
    avatar.set_size_request(36, 36);
    avatar.set_halign(gtk::Align::Center);
    avatar.set_valign(gtk::Align::Start);

    let textos = gtk::Box::new(gtk::Orientation::Vertical, 0);
    textos.set_hexpand(true);
    textos.set_valign(gtk::Align::Start);

    let titulo = gtk::Label::new(Some(&video.titulo));
    titulo.add_css_class("titulo-video");
    titulo.set_wrap(true);
    titulo.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    titulo.set_lines(2);
    titulo.set_ellipsize(gtk::pango::EllipsizeMode::End);
    titulo.set_xalign(0.0);
    titulo.set_halign(gtk::Align::Fill);
    titulo.set_hexpand(true);

    let canal_rotulo = gtk::Label::new(Some(canal));
    canal_rotulo.add_css_class("canal");
    canal_rotulo.set_xalign(0.0);
    canal_rotulo.set_ellipsize(gtk::pango::EllipsizeMode::End);

    let mut partes = vec![formato::visualizacoes_compactas(video.visualizacoes)];

    if let Some(publicado) = video
        .publicado_em
        .as_deref()
        .and_then(formato::tempo_relativo)
    {
        partes.push(publicado);
    }

    let meta = gtk::Label::new(Some(&partes.join(" • ")));
    meta.add_css_class("meta");
    meta.set_xalign(0.0);
    meta.set_ellipsize(gtk::pango::EllipsizeMode::End);

    textos.append(&titulo);
    textos.append(&canal_rotulo);
    textos.append(&meta);

    let menu = botao_icone("view-more-horizontal-symbolic", 18);
    menu.add_css_class("menu");
    menu.set_valign(gtk::Align::Start);
    menu.set_tooltip_text(Some("Mais opções"));

    info.append(&avatar);
    info.append(&textos);
    info.append(&menu);

    cartao.append(&info);

    let clique = gtk::GestureClick::new();
    clique.set_propagation_phase(gtk::PropagationPhase::Capture);
    let sender_clique = sender.clone();
    let url = video.url.clone();
    let titulo_clique = video.titulo.clone();
    clique.connect_released(move |_, _, _, _| {
        sender_clique.input(Mensagem::AbrirVideo {
            url: url.clone(),
            titulo: titulo_clique.clone(),
        });
    });
    cartao.add_controller(clique);

    cartao
}

fn etiqueta_miniatura(texto: &str) -> gtk::Label {
    let etiqueta = gtk::Label::new(Some(texto));
    etiqueta.add_css_class("duracao");
    etiqueta.set_halign(gtk::Align::End);
    etiqueta.set_valign(gtk::Align::End);
    etiqueta.set_margin_end(8);
    etiqueta.set_margin_bottom(8);
    etiqueta
}

fn inicial(canal: &str) -> String {
    canal
        .trim()
        .chars()
        .next()
        .map(|caractere| caractere.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

fn classe_avatar(indice: usize) -> &'static str {
    const CLASSES: [&str; 6] = [
        "avatar-1", "avatar-2", "avatar-3", "avatar-4", "avatar-5", "avatar-6",
    ];

    CLASSES[indice % CLASSES.len()]
}

fn botao_icone(icone: &str, tamanho: i32) -> gtk::Button {
    let botao = gtk::Button::new();
    botao.add_css_class("icone");
    botao.set_cursor_from_name(Some("pointer"));

    let imagem = gtk::Image::from_icon_name(icone);
    imagem.set_pixel_size(tamanho);
    botao.set_child(Some(&imagem));

    botao
}
