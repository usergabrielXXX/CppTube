use relm4::adw;
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::prelude::*;
use std::path::PathBuf;

use crate::erro::Erro;

const ESTILO: &str = include_str!("../gui/relm4/estilo.css");

/// Um vídeo de exemplo do protótipo visual.
struct Exemplo {
    titulo: &'static str,
    canal: &'static str,
    meta: &'static str,
    duracao: &'static str,
    arquivo: &'static str,
    inicial: &'static str,
    classe_avatar: &'static str,
    verificado: bool,
}

const EXEMPLOS: [Exemplo; 6] = [
    Exemplo {
        titulo: "FIUK VENDEU A ALMA E FEZ CONTEÚDO COM A ANDRESSA URACH",
        canal: "Rafael Aires",
        meta: "628 mil visualizações • há 12 h",
        duracao: "12:05",
        arquivo: "fiuk.jpg",
        inicial: "R",
        classe_avatar: "avatar-1",
        verificado: true,
    },
    Exemplo {
        titulo: "DIREITA ENTRA EM GUERRA CIVIL, NIKOLAS TENTA TOMAR O LUGAR DO BOLSONARISMO",
        canal: "Desmascarando",
        meta: "57 mil visualizações • há 5 h",
        duracao: "15:16",
        arquivo: "direita.jpg",
        inicial: "D",
        classe_avatar: "avatar-2",
        verificado: true,
    },
    Exemplo {
        titulo: "Microsoft pede ação urgente para frear inteligência artificial | CNN 360°",
        canal: "CNN Brasil",
        meta: "67 mil visualizações • há 11 h",
        duracao: "4:12",
        arquivo: "microsoft.jpg",
        inicial: "C",
        classe_avatar: "avatar-3",
        verificado: true,
    },
    Exemplo {
        titulo: "Jornal Nacional ao vivo | 10 de dezembro de 2026",
        canal: "Jornal Nacional",
        meta: "1,2 mi de visualizações • há 2 h",
        duracao: "1:03:22",
        arquivo: "jn.jpg",
        inicial: "JN",
        classe_avatar: "avatar-4",
        verificado: true,
    },
    Exemplo {
        titulo: "SBT Notícias | 10 de dezembro de 2026",
        canal: "SBT News",
        meta: "89 mil visualizações • há 3 h",
        duracao: "1:12:44",
        arquivo: "sbt.jpg",
        inicial: "S",
        classe_avatar: "avatar-5",
        verificado: true,
    },
    Exemplo {
        titulo: "Metrópoles explica: o que está em jogo na política brasileira",
        canal: "Metrópoles",
        meta: "45 mil visualizações • há 6 h",
        duracao: "8:31",
        arquivo: "metropoles.jpg",
        inicial: "M",
        classe_avatar: "avatar-6",
        verificado: false,
    },
];

struct JanelaPrincipal {
    termo: String,
}

#[derive(Debug)]
enum Mensagem {
    Buscar(String),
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
        montar(&root, &sender);

        let model = JanelaPrincipal {
            termo: String::new(),
        };

        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, mensagem: Self::Input, _sender: ComponentSender<Self>) {
        match mensagem {
            Mensagem::Buscar(termo) => {
                self.termo = termo.trim().to_string();
                println!("busca do protótipo: {}", self.termo);
            }
        }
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

fn montar(janela: &gtk::ApplicationWindow, sender: &ComponentSender<JanelaPrincipal>) {
    let raiz = gtk::Box::new(gtk::Orientation::Vertical, 0);

    let topo = montar_topo(janela, sender);
    let corpo = montar_corpo();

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
    let sair = gtk::Button::with_label("Sair");
    sair.add_css_class("flat");
    let janela_sair = janela.clone();
    sair.connect_clicked(move |_| janela_sair.close());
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

fn montar_corpo() -> gtk::Box {
    let corpo = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    corpo.set_vexpand(true);

    corpo.append(&montar_lateral());

    let principal = gtk::Box::new(gtk::Orientation::Vertical, 0);
    principal.set_hexpand(true);

    principal.append(&montar_chips());

    let conteudo = gtk::Box::new(gtk::Orientation::Vertical, 0);
    conteudo.add_css_class("conteudo");
    conteudo.set_hexpand(true);
    conteudo.set_margin_start(32);
    conteudo.set_margin_end(50);
    conteudo.set_margin_top(20);
    conteudo.set_margin_bottom(24);

    let grade = gtk::Grid::new();
    grade.set_column_spacing(16);
    grade.set_row_spacing(8);
    grade.set_column_homogeneous(true);
    grade.set_halign(gtk::Align::Fill);
    grade.set_hexpand(true);
    grade.set_valign(gtk::Align::Start);

    for (indice, exemplo) in EXEMPLOS.iter().enumerate() {
        let cartao = montar_cartao(exemplo);
        grade.attach(&cartao, (indice % 3) as i32, (indice / 3) as i32, 1, 1);
    }

    conteudo.append(&grade);

    let rolagem = gtk::ScrolledWindow::new();
    rolagem.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    rolagem.set_hexpand(true);
    rolagem.set_vexpand(true);
    rolagem.set_child(Some(&conteudo));

    principal.append(&rolagem);
    corpo.append(&principal);

    corpo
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

fn montar_chips() -> gtk::ScrolledWindow {
    let chips = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    chips.add_css_class("chips");
    chips.set_valign(gtk::Align::Center);

    for (indice, rotulo) in [
        "Tudo",
        "Notícias",
        "Podcasts",
        "Jogos",
        "Música",
        "Inteligência artificial",
        "Mixes",
        "Linux",
        "Economia",
        "Hardware de computador",
        "Ao vivo",
        "Psicologia",
    ]
    .iter()
    .enumerate()
    {
        let botao = gtk::Button::with_label(rotulo);
        botao.add_css_class("chip");
        if indice == 0 {
            botao.add_css_class("chip-ativo");
        }
        botao.set_cursor_from_name(Some("pointer"));
        chips.append(&botao);
    }

    let rolagem = gtk::ScrolledWindow::new();
    rolagem.set_policy(gtk::PolicyType::External, gtk::PolicyType::Never);
    rolagem.set_height_request(56);
    rolagem.set_child(Some(&chips));

    rolagem
}

fn montar_cartao(exemplo: &Exemplo) -> gtk::Box {
    let cartao = gtk::Box::new(gtk::Orientation::Vertical, 0);
    cartao.set_hexpand(true);
    cartao.set_width_request(0);

    let miniatura = gtk::Overlay::new();
    miniatura.add_css_class("miniatura");
    miniatura.set_overflow(gtk::Overflow::Hidden);
    miniatura.set_hexpand(true);
    miniatura.set_size_request(-1, 202);

    let caminho = caminho_exemplo(exemplo.arquivo);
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

    let duracao = gtk::Label::new(Some(exemplo.duracao));
    duracao.add_css_class("duracao");
    duracao.set_halign(gtk::Align::End);
    duracao.set_valign(gtk::Align::End);
    duracao.set_margin_end(8);
    duracao.set_margin_bottom(8);
    miniatura.add_overlay(&duracao);

    let clique = gtk::GestureClick::new();
    let titulo_clique = exemplo.titulo.to_string();
    clique.connect_released(move |_, _, _, _| {
        println!("vídeo selecionado: {titulo_clique}");
    });
    miniatura.add_controller(clique);

    cartao.append(&miniatura);

    let info = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    info.set_margin_top(12);
    info.set_hexpand(true);

    let avatar = gtk::Label::new(Some(exemplo.inicial));
    avatar.add_css_class("avatar-canal");
    avatar.add_css_class(exemplo.classe_avatar);
    avatar.set_size_request(36, 36);
    avatar.set_halign(gtk::Align::Center);
    avatar.set_valign(gtk::Align::Start);

    let textos = gtk::Box::new(gtk::Orientation::Vertical, 0);
    textos.set_hexpand(true);
    textos.set_valign(gtk::Align::Start);

    let titulo = gtk::Label::new(Some(exemplo.titulo));
    titulo.add_css_class("titulo-video");
    titulo.set_wrap(true);
    titulo.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    titulo.set_lines(2);
    titulo.set_ellipsize(gtk::pango::EllipsizeMode::End);
    titulo.set_xalign(0.0);
    titulo.set_halign(gtk::Align::Fill);
    titulo.set_hexpand(true);

    let linha_canal = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    linha_canal.set_halign(gtk::Align::Start);

    let canal = gtk::Label::new(Some(exemplo.canal));
    canal.add_css_class("canal");
    canal.set_xalign(0.0);
    linha_canal.append(&canal);

    if exemplo.verificado {
        let selo = gtk::Image::from_icon_name("object-select-symbolic");
        selo.add_css_class("verificado");
        selo.set_pixel_size(12);
        selo.set_valign(gtk::Align::Center);
        linha_canal.append(&selo);
    }

    let meta = gtk::Label::new(Some(exemplo.meta));
    meta.add_css_class("meta");
    meta.set_xalign(0.0);
    meta.set_ellipsize(gtk::pango::EllipsizeMode::End);

    textos.append(&titulo);
    textos.append(&linha_canal);
    textos.append(&meta);

    let menu = botao_icone("view-more-horizontal-symbolic", 18);
    menu.add_css_class("menu");
    menu.set_valign(gtk::Align::Start);
    menu.set_tooltip_text(Some("Mais opções"));

    info.append(&avatar);
    info.append(&textos);
    info.append(&menu);

    cartao.append(&info);

    cartao
}

fn caminho_exemplo(nome: &str) -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .ok()
        .filter(|diretorio| !diretorio.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .filter(|diretorio| !diretorio.trim().is_empty())
                .map(|diretorio| PathBuf::from(diretorio).join(".cache"))
        })
        .unwrap_or_else(std::env::temp_dir);

    base.join("rusttube").join("exemplos").join(nome)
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
