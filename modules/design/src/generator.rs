//! Offline screen generator: picks a built-in template from the prompt's words and
//! builds a node tree that uses theme tokens. Also understands simple edit prompts.

use crate::model::*;
use crate::theme::Theme;

// ------------------------------------------------------------------ small builders

fn txt(s: &str, style: &str) -> Node {
    Node::new(Kind::Text).with(|p| {
        p.text = s.into();
        p.text_style = style.into();
    })
}
fn txtc(s: &str, style: &str, color: &str) -> Node {
    txt(s, style).with(|p| p.color = color.into())
}
fn bold(mut n: Node) -> Node {
    n.props.bold = true;
    n
}
fn fillw(mut n: Node) -> Node {
    n.props.width = Size::Fill;
    n
}
fn row(cs: Vec<Node>) -> Node {
    Node::new(Kind::Row).children(cs)
}
fn row_between(cs: Vec<Node>) -> Node {
    Node::new(Kind::Row)
        .with(|p| p.main_align = MainAlign::SpaceBetween)
        .children(cs)
}
fn col(gap: f32, cs: Vec<Node>) -> Node {
    Node::new(Kind::Column).with(|p| p.gap = gap).children(cs)
}
fn hug_col(gap: f32, cs: Vec<Node>) -> Node {
    col(gap, cs).with(|p| p.width = Size::Hug)
}
fn card(cs: Vec<Node>) -> Node {
    Node::new(Kind::Container)
        .named("Card")
        .child(col(12.0, cs).named("Content"))
}
fn card_pad(pad: f32, cs: Vec<Node>) -> Node {
    card(cs).with(|p| p.padding = [pad; 4])
}
fn icon(name: &str, size: f32) -> Node {
    Node::new(Kind::Icon).with(|p| {
        p.icon = name.into();
        p.font_size = size;
    })
}
fn iconc(name: &str, size: f32, color: &str) -> Node {
    icon(name, size).with(|p| p.color = color.into())
}
fn btn(label: &str) -> Node {
    Node::new(Kind::Button).with(|p| p.text = label.into())
}
fn btn_full(label: &str) -> Node {
    fillw(btn(label)).with(|p| p.padding = [20.0, 16.0, 20.0, 16.0])
}
fn btn_outline(label: &str) -> Node {
    btn(label).with(|p| {
        p.fill = "surface".into();
        p.color = "primary_text".into();
        p.border_width = 1.0;
        p.border_color = "outline".into();
    })
}
fn chip(label: &str, active: bool) -> Node {
    Node::new(Kind::Chip).with(|p| {
        p.text = label.into();
        if active {
            p.fill = "primary".into();
            p.color = "on_primary".into();
        }
    })
}
fn badge(label: &str, good: bool) -> Node {
    Node::new(Kind::Badge).with(|p| {
        p.text = label.into();
        if !good {
            p.fill = "error".into();
            p.color = "on_error".into();
        }
    })
}
fn img(h: f32) -> Node {
    Node::new(Kind::Image).with(|p| p.height = Size::Fixed(h))
}
fn img_sq(s: f32) -> Node {
    Node::new(Kind::Image).with(|p| {
        p.width = Size::Fixed(s);
        p.height = Size::Fixed(s);
        p.radius = 12.0;
    })
}
fn avatar(initials: &str, size: f32) -> Node {
    Node::new(Kind::Avatar).with(|p| {
        p.text = initials.into();
        p.font_size = size;
    })
}
fn divider() -> Node {
    Node::new(Kind::Divider)
}
fn vspace(h: f32) -> Node {
    Node::new(Kind::Spacer).with(|p| {
        p.width = Size::Fixed(1.0);
        p.height = Size::Fixed(h);
    })
}
fn switch(on: bool) -> Node {
    Node::new(Kind::Switch).with(|p| p.checked = on)
}
fn field(hint: &str, ic: &str) -> Node {
    Node::new(Kind::TextField).with(|p| {
        p.text = hint.into();
        p.icon = ic.into();
    })
}

fn screen(cs: Vec<Node>) -> Node {
    Node::new(Kind::Column)
        .named("Screen")
        .with(|p| {
            p.padding = [24.0, 56.0, 24.0, 32.0];
            p.gap = 24.0;
            p.fill = "background".into();
            p.cross_align = CrossAlign::Stretch;
        })
        .children(cs)
}

fn list_row(ic: &str, title: &str, sub: &str, trailing: Node) -> Node {
    row(vec![
        Node::new(Kind::Container)
            .named("Icon Box")
            .with(|p| {
                p.width = Size::Fixed(44.0);
                p.height = Size::Fixed(44.0);
                p.padding = [0.0; 4];
                p.fill = "secondary_background".into();
                p.border_width = 0.0;
                p.radius = 12.0;
            })
            .child(iconc(ic, 20.0, "primary_text")),
        fillw(hug_col(2.0, vec![bold(txt(title, "body_medium")), txtc(sub, "body_small", "secondary_text")])),
        trailing,
    ])
    .with(|p| p.gap = 14.0)
}

// ------------------------------------------------------------------ templates

pub struct Template {
    pub key: &'static str,
    pub title: &'static str,
    pub words: &'static [&'static str],
}

pub const TEMPLATES: &[Template] = &[
    Template { key: "dashboard", title: "Dashboard", words: &["dashboard", "finance", "invoice", "revenue", "analytics", "sales", "bank", "money", "budget", "stats", "admin", "crm", "wallet"] },
    Template { key: "music", title: "Now Playing", words: &["music", "song", "player", "playlist", "podcast", "audio", "spotify", "album", "radio"] },
    Template { key: "settings", title: "Settings", words: &["settings", "preferences", "setting", "notifications", "privacy", "parametre", "réglages", "reglages"] },
    Template { key: "tasks", title: "Task List", words: &["task", "todo", "to-do", "checklist", "tasks", "planner", "project", "tâches", "taches"] },
    Template { key: "welcome", title: "Welcome", words: &["welcome", "login", "sign", "signup", "onboarding", "auth", "register", "connexion", "bienvenue"] },
    Template { key: "profile", title: "Profile", words: &["profile", "social", "portfolio", "creator", "follow", "profil"] },
    Template { key: "shop", title: "Shop", words: &["shop", "store", "product", "ecommerce", "checkout", "cart", "sneaker", "fashion", "boutique", "commerce"] },
    Template { key: "chat", title: "Messages", words: &["chat", "message", "messages", "inbox", "conversation", "messenger", "assistant"] },
    Template { key: "fitness", title: "Activity", words: &["fitness", "health", "workout", "heart", "sleep", "activity", "run", "steps", "sport", "santé", "sante"] },
    Template { key: "travel", title: "Trip Details", words: &["travel", "trip", "hotel", "flight", "booking", "property", "estate", "house", "rental", "voyage"] },
    Template { key: "news", title: "Explore", words: &["news", "blog", "article", "feed", "reading", "book", "library", "magazine", "explore", "livre"] },
];

pub fn pick_template(prompt: &str) -> Option<&'static Template> {
    let l = prompt.to_lowercase();
    let words: Vec<&str> = l
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != 'é' && c != 'â')
        .filter(|w| !w.is_empty())
        .collect();
    let mut best: Option<(&Template, usize)> = None;
    for t in TEMPLATES {
        let score = t
            .words
            .iter()
            .filter(|w| words.iter().any(|x| x.starts_with(*w) || *x == **w))
            .count();
        if score > 0 && best.map(|b| score > b.1).unwrap_or(true) {
            best = Some((t, score));
        }
    }
    best.map(|b| b.0)
}

pub fn build(key: &str, desktop: bool) -> Node {
    let body = match key {
        "dashboard" => dashboard(),
        "music" => music(),
        "settings" => settings(),
        "tasks" => tasks(),
        "welcome" => welcome(),
        "profile" => profile(),
        "shop" => shop(),
        "chat" => chat(),
        "fitness" => fitness(),
        "travel" => travel(),
        "news" => news(),
        _ => generic("New Screen"),
    };
    if desktop {
        desktopify(body)
    } else {
        body
    }
}

fn desktopify(mobile: Node) -> Node {
    let mut main = mobile;
    main.name = "Main".into();
    main.props.width = Size::Fill;
    main.props.height = Size::Fill;
    main.props.padding = [48.0, 40.0, 48.0, 40.0];
    let nav = |ic: &str, label: &str, active: bool| {
        row(vec![iconc(ic, 18.0, if active { "primary" } else { "secondary_text" }), txtc(label, "label_large", if active { "primary_text" } else { "secondary_text" })])
            .with(|p| {
                p.gap = 12.0;
                p.padding = [12.0, 10.0, 12.0, 10.0];
                p.radius = 10.0;
                if active {
                    p.fill = "surface".into();
                }
            })
            .named(label)
    };
    let sidebar = col(
        4.0,
        vec![
            row(vec![avatar("◆", 28.0), bold(txt("Workspace", "title_small"))]).with(|p| p.gap = 10.0),
            vspace(20.0),
            nav("home", "Overview", true),
            nav("chart", "Reports", false),
            nav("calendar", "Schedule", false),
            nav("chat", "Messages", false),
            nav("settings", "Settings", false),
        ],
    )
    .named("Sidebar")
    .with(|p| {
        p.width = Size::Fixed(240.0);
        p.height = Size::Fill;
        p.padding = [20.0, 28.0, 20.0, 28.0];
        p.fill = "secondary_background".into();
    });
    Node::new(Kind::Row)
        .named("Shell")
        .with(|p| {
            p.width = Size::Fill;
            p.height = Size::Fill;
            p.cross_align = CrossAlign::Stretch;
            p.gap = 0.0;
            p.fill = "background".into();
        })
        .children(vec![sidebar, main])
}

pub fn dashboard() -> Node {
    let stat = |ic: &str, label: &str, value: &str, delta: &str, good: bool| {
        fillw(card_pad(
            16.0,
            vec![
                row_between(vec![iconc(ic, 20.0, if good { "success" } else { "error" }), txtc(delta, "label_medium", if good { "success" } else { "error" })]),
                txtc(label, "label_medium", "secondary_text"),
                bold(txt(value, "title_large")),
            ],
        ))
        .named("Stat Card")
    };
    let action = |ic: &str, label: &str| {
        fillw(card_pad(
            16.0,
            vec![icon(ic, 26.0), txt(label, "label_medium")],
        ))
        .with(|p| p.children_align_center())
    };
    screen(vec![
        row_between(vec![
            hug_col(2.0, vec![bold(txt("NORTHWIND", "title_large")), txtc("Overview · this week", "body_small", "secondary_text")]),
            avatar("JD", 44.0),
        ])
        .named("Header"),
        row_between(vec![bold(txt("Revenue", "title_medium")), chip("Last 7 days", false)]),
        card_pad(
            20.0,
            vec![
                bold(txt("$24,180", "headline_medium")),
                Node::new(Kind::LineChart).with(|p| {
                    p.values = vec![12.0, 15.0, 13.5, 18.0, 16.5, 21.0, 23.5];
                    p.filled_chart = true;
                    p.height = Size::Fixed(130.0);
                }),
                row_between(["M", "T", "W", "T", "F", "S", "S"].iter().map(|d| txtc(d, "label_small", "secondary_text")).collect()),
            ],
        )
        .named("Chart Card"),
        row(vec![stat("check", "PAID", "$12,450", "+12%", true), stat("warning", "UNPAID", "$3,120", "-5%", false)]).with(|p| p.gap = 12.0),
        row(vec![action("plus", "New invoice"), action("user", "Add client"), action("chart", "Reports")]).with(|p| p.gap = 12.0).named("Quick Actions"),
        row_between(vec![bold(txt("Recent transactions", "title_medium")), txtc("View all", "label_medium", "primary")]),
        list_row("card", "Blue Harbor Ltd", "#INV-1042 · Today", bold(txt("$2,400", "body_medium"))),
        list_row("card", "Maple & Co", "#INV-1041 · Yesterday", bold(txt("$860", "body_medium"))),
    ])
}

trait CenterKids {
    fn children_align_center(&mut self);
}
impl CenterKids for Props {
    fn children_align_center(&mut self) {
        self.align_x = 0.0;
    }
}

pub fn music() -> Node {
    let ctrl = |ic: &str| iconc(ic, 26.0, "primary_text");
    screen(vec![
        row_between(vec![
            ctrl("down"),
            hug_col(2.0, vec![txtc("PLAYING FROM PLAYLIST", "label_small", "secondary_text"), bold(txt("Evening Mix", "title_small"))])
                .with(|p| p.cross_align = CrossAlign::Center),
            ctrl("more"),
        ])
        .named("Top Bar"),
        img(330.0).with(|p| p.radius = 20.0).named("Cover Art"),
        row_between(vec![
            hug_col(4.0, vec![bold(txt("Neon Harbor", "headline_small")), txtc("The Quiet Static", "body_large", "secondary_text")]),
            iconc("heart", 28.0, "primary"),
        ]),
        col(6.0, vec![
            Node::new(Kind::Slider).with(|p| p.value = 0.42),
            row_between(vec![txtc("1:42", "label_small", "secondary_text"), txtc("3:58", "label_small", "secondary_text")]),
        ]),
        row_between(vec![
            ctrl("shuffle"),
            ctrl("previous"),
            Node::new(Kind::Container)
                .named("Play Button")
                .with(|p| {
                    p.width = Size::Fixed(72.0);
                    p.height = Size::Fixed(72.0);
                    p.radius = 9999.0;
                    p.fill = "primary".into();
                    p.border_width = 0.0;
                    p.padding = [0.0; 4];
                    p.shadow = "lg".into();
                })
                .child(iconc("pause", 30.0, "on_primary")),
            ctrl("next"),
            ctrl("repeat"),
        ])
        .named("Controls"),
        card_pad(
            16.0,
            vec![row_between(
                [("phone", "Devices"), ("chat", "Lyrics"), ("menu", "Queue"), ("forward", "Share")]
                    .iter()
                    .map(|(i, l)| hug_col(6.0, vec![iconc(i, 22.0, "secondary_text"), txtc(l, "label_small", "secondary_text")]).with(|p| p.cross_align = CrossAlign::Center))
                    .collect(),
            )],
        ),
    ])
}

pub fn settings() -> Node {
    let item = |ic: &str, label: &str, on: Option<bool>| {
        let trailing = match on {
            Some(v) => switch(v),
            None => iconc("forward", 16.0, "secondary_text"),
        };
        row(vec![iconc(ic, 20.0, "primary_text"), fillw(txt(label, "body_medium")), trailing])
            .with(|p| {
                p.gap = 14.0;
                p.padding = [0.0, 6.0, 0.0, 6.0];
            })
            .named(label)
    };
    screen(vec![
        bold(txt("Settings", "headline_medium")),
        card_pad(
            16.0,
            vec![row(vec![
                avatar("SM", 52.0),
                fillw(hug_col(2.0, vec![bold(txt("Sam Moreau", "title_small")), txtc("sam@example.com", "body_small", "secondary_text")])),
                iconc("forward", 16.0, "secondary_text"),
            ])
            .with(|p| p.gap = 14.0)],
        )
        .named("Profile Card"),
        txtc("PREFERENCES", "label_small", "secondary_text"),
        card_pad(16.0, vec![item("bell", "Push notifications", Some(true)), divider(), item("moon", "Dark mode", Some(false)), divider(), item("globe", "Language", None)]),
        txtc("ACCOUNT", "label_small", "secondary_text"),
        card_pad(16.0, vec![item("lock", "Privacy & security", None), divider(), item("card", "Payment methods", None), divider(), item("info", "Help center", None)]),
        btn_outline("Log out").with(|p| {
            p.width = Size::Fill;
            p.color = "error".into();
        }),
    ])
}

pub fn tasks() -> Node {
    let task = |title: &str, sub: &str, done: bool, tag: &str| {
        row(vec![
            Node::new(Kind::Checkbox).with(|p| p.checked = done),
            fillw(hug_col(2.0, vec![bold(txt(title, "body_medium")), txtc(sub, "body_small", "secondary_text")])),
            chip(tag, false),
        ])
        .with(|p| {
            p.gap = 14.0;
            p.padding = [16.0; 4];
            p.fill = "surface".into();
            p.radius = 14.0;
        })
        .named("Task")
    };
    screen(vec![
        row_between(vec![
            hug_col(2.0, vec![txtc("Thursday, 14 March", "body_small", "secondary_text"), bold(txt("My Tasks", "headline_medium"))]),
            avatar("LK", 44.0),
        ]),
        card_pad(
            18.0,
            vec![
                row_between(vec![bold(txt("Today's progress", "title_small")), txtc("5 of 8", "label_medium", "secondary_text")]),
                Node::new(Kind::Progress).with(|p| p.value = 0.62),
            ],
        ),
        row(vec![chip("All", true), chip("Work", false), chip("Personal", false), chip("Errands", false)]),
        task("Review design draft", "10:00 · Studio", true, "Work"),
        task("Call the plumber", "12:30", false, "Home"),
        task("Prepare slides", "15:00 · Team sync", false, "Work"),
        task("Buy groceries", "18:00", false, "Errands"),
        row(vec![btn("+  New task").with(|p| {
            p.radius = 9999.0;
            p.shadow = "lg".into();
        })])
        .with(|p| p.main_align = MainAlign::End),
    ])
}

pub fn welcome() -> Node {
    screen(vec![
        img(300.0).with(|p| p.radius = 28.0).named("Hero"),
        col(10.0, vec![bold(txt("Plan less, live more", "headline_large")), txtc("Organise your week in minutes with smart lists and gentle reminders.", "body_large", "secondary_text")]),
        field("Email address", "mail"),
        field("Password", "lock"),
        btn_full("Get started"),
        row(vec![txtc("Already have an account?", "body_small", "secondary_text"), bold(txtc("Sign in", "body_small", "primary"))])
            .with(|p| {
                p.main_align = MainAlign::Center;
                p.gap = 6.0;
            }),
    ])
}

pub fn profile() -> Node {
    let stat = |v: &str, l: &str| fillw(hug_col(2.0, vec![bold(txt(v, "title_large")), txtc(l, "label_small", "secondary_text")]).with(|p| p.cross_align = CrossAlign::Center));
    let grid_row = || row(vec![fillw(img(110.0).with(|p| p.radius = 12.0)), fillw(img(110.0).with(|p| p.radius = 12.0)), fillw(img(110.0).with(|p| p.radius = 12.0))]).with(|p| p.gap = 8.0);
    screen(vec![
        row_between(vec![iconc("back", 22.0, "primary_text"), iconc("more", 22.0, "primary_text")]),
        col(8.0, vec![avatar("AL", 96.0), bold(txt("Ava Lindqvist", "headline_small")), txtc("Product designer · Oslo", "body_medium", "secondary_text")]).with(|p| p.cross_align = CrossAlign::Center),
        row(vec![stat("128", "Posts"), stat("4.2k", "Followers"), stat("310", "Following")]),
        row(vec![fillw(btn("Follow")), fillw(btn_outline("Message"))]).with(|p| p.gap = 12.0),
        grid_row(),
        grid_row(),
    ])
}

pub fn shop() -> Node {
    let product = |name: &str, price: &str| {
        fillw(col(8.0, vec![img(150.0).with(|p| p.radius = 16.0), bold(txt(name, "body_medium")), txtc(price, "body_small", "secondary_text")]))
    };
    screen(vec![
        row_between(vec![iconc("menu", 24.0, "primary_text"), bold(txt("Stride", "title_large")), iconc("cart", 24.0, "primary_text")]),
        field("Search shoes, bags…", "search"),
        row(vec![chip("All", true), chip("Running", false), chip("Lifestyle", false), chip("Sale", false)]),
        card_pad(
            16.0,
            vec![
                img(200.0).with(|p| p.radius = 14.0),
                row_between(vec![
                    hug_col(2.0, vec![bold(txt("Cloud Runner 2", "title_medium")), txtc("Lightweight daily trainer", "body_small", "secondary_text")]),
                    bold(txt("$129", "title_large")),
                ]),
                btn_full("Add to cart"),
            ],
        )
        .named("Featured"),
        row(vec![product("Trail Mid", "$149"), product("Court Low", "$99")]).with(|p| p.gap = 12.0),
    ])
}

pub fn chat() -> Node {
    let bubble = |text: &str, mine: bool| {
        let b = Node::new(Kind::Container)
            .named(if mine { "My Message" } else { "Their Message" })
            .with(|p| {
                p.width = Size::Hug;
                p.padding = [14.0, 10.0, 14.0, 10.0];
                p.border_width = 0.0;
                p.radius = 18.0;
                p.fill = if mine { "primary".into() } else { "secondary_background".into() };
            })
            .child(txtc(text, "body_medium", if mine { "on_primary" } else { "primary_text" }).with(|p| p.width = Size::Fixed(220.0)));
        row(vec![b]).with(|p| p.main_align = if mine { MainAlign::End } else { MainAlign::Start })
    };
    screen(vec![
        row(vec![
            iconc("back", 22.0, "primary_text"),
            avatar("MR", 40.0),
            fillw(hug_col(2.0, vec![bold(txt("Mia Rossi", "title_small")), txtc("Online", "label_small", "success")])),
            iconc("phone", 22.0, "primary_text"),
        ])
        .with(|p| p.gap = 12.0)
        .named("Header"),
        txtc("Today 09:41", "label_small", "secondary_text").with(|p| {
            p.width = Size::Fill;
            p.text_align = TextAlign::Center;
        }),
        bubble("Hey! Are we still on for the gallery tomorrow?", false),
        bubble("Yes! 11am at the entrance works for me.", true),
        bubble("Perfect. I'll grab the tickets online.", false),
        bubble("Great, see you there 🙂", true),
        Node::new(Kind::Spacer).with(|p| {
            p.width = Size::Fixed(1.0);
            p.height = Size::Fill;
        }),
        row(vec![fillw(field("Write a message…", "")), Node::new(Kind::Container)
            .with(|p| {
                p.width = Size::Fixed(48.0);
                p.height = Size::Fixed(48.0);
                p.radius = 9999.0;
                p.fill = "primary".into();
                p.border_width = 0.0;
                p.padding = [0.0; 4];
            })
            .child(iconc("up", 20.0, "on_primary"))])
        .with(|p| p.gap = 10.0)
        .named("Composer"),
    ])
}

pub fn fitness() -> Node {
    screen(vec![
        row_between(vec![
            hug_col(2.0, vec![txtc("Good morning", "body_small", "secondary_text"), bold(txt("Your activity", "headline_medium"))]),
            iconc("bell", 24.0, "primary_text"),
        ]),
        card_pad(
            18.0,
            vec![
                row_between(vec![row(vec![iconc("fire", 20.0, "warning"), bold(txt("Steps", "title_small"))]).with(|p| {
                    p.gap = 8.0;
                    p.width = Size::Hug;
                }), txtc("Goal 10,000", "label_small", "secondary_text")]),
                bold(txt("7,482", "headline_large")),
                Node::new(Kind::Progress).with(|p| {
                    p.value = 0.75;
                    p.height = Size::Fixed(10.0);
                }),
            ],
        ),
        card_pad(
            18.0,
            vec![
                row_between(vec![row(vec![iconc("heart", 20.0, "error"), bold(txt("Heart rate", "title_small"))]).with(|p| {
                    p.gap = 8.0;
                    p.width = Size::Hug;
                }), txtc("72 bpm", "label_medium", "secondary_text")]),
                Node::new(Kind::LineChart).with(|p| {
                    p.values = vec![68.0, 72.0, 70.0, 84.0, 78.0, 74.0, 71.0, 76.0];
                    p.color = "error".into();
                    p.height = Size::Fixed(90.0);
                }),
            ],
        ),
        row(vec![
            fillw(card_pad(16.0, vec![iconc("moon", 20.0, "info"), txtc("Sleep", "label_medium", "secondary_text"), bold(txt("7h 20m", "title_large"))])),
            fillw(card_pad(16.0, vec![iconc("bolt", 20.0, "warning"), txtc("Energy", "label_medium", "secondary_text"), bold(txt("540 kcal", "title_large"))])),
        ])
        .with(|p| p.gap = 12.0),
        card_pad(18.0, vec![bold(txt("This week", "title_small")), Node::new(Kind::BarChart).with(|p| p.values = vec![5.0, 7.0, 6.5, 9.0, 4.0, 8.0, 7.5])]),
    ])
}

pub fn travel() -> Node {
    screen(vec![
        img(260.0).with(|p| p.radius = 24.0).named("Photo"),
        row_between(vec![
            hug_col(4.0, vec![bold(txt("Cliffside Cabin", "headline_small")), row(vec![iconc("pin", 16.0, "secondary_text"), txtc("Lofoten, Norway", "body_small", "secondary_text")]).with(|p| {
                p.gap = 4.0;
                p.width = Size::Hug;
            })]),
            row(vec![iconc("star", 18.0, "warning"), bold(txt("4.9", "title_small"))]).with(|p| {
                p.gap = 4.0;
                p.width = Size::Hug;
            }),
        ]),
        row(vec![chip("2 guests", false), chip("1 bedroom", false), chip("Wi-Fi", false), chip("Sauna", false)]),
        txtc("A quiet timber cabin above the fjord with floor-to-ceiling windows, a wood stove and a private path down to the water.", "body_medium", "secondary_text"),
        list_row("calendar", "12 – 16 Sep", "4 nights", iconc("edit", 18.0, "secondary_text")),
        Node::new(Kind::Spacer).with(|p| {
            p.width = Size::Fixed(1.0);
            p.height = Size::Fill;
        }),
        row_between(vec![
            hug_col(0.0, vec![bold(txt("$186", "title_large")), txtc("per night", "body_small", "secondary_text")]),
            btn("Book now").with(|p| p.padding = [32.0, 16.0, 32.0, 16.0]),
        ]),
    ])
}

pub fn news() -> Node {
    let item = |title: &str, meta: &str| row(vec![img_sq(72.0), fillw(hug_col(4.0, vec![bold(txt(title, "body_medium")), txtc(meta, "body_small", "secondary_text")]))]).with(|p| p.gap = 14.0);
    screen(vec![
        row_between(vec![bold(txt("Explore", "headline_medium")), iconc("search", 24.0, "primary_text")]),
        row(vec![chip("For you", true), chip("Design", false), chip("Science", false), chip("Culture", false)]),
        card_pad(
            0.0,
            vec![
                img(190.0).with(|p| p.radius = 0.0),
                col(6.0, vec![txtc("DESIGN", "label_small", "primary"), bold(txt("Why calm interfaces win our attention", "title_large")), txtc("6 min read · Jun 4", "body_small", "secondary_text")])
                    .with(|p| p.padding = [16.0, 4.0, 16.0, 16.0]),
            ],
        )
        .named("Featured"),
        bold(txt("Latest", "title_medium")),
        item("The small habits behind great teams", "4 min read"),
        item("Cities that redesigned their streets", "8 min read"),
        item("A field guide to colour systems", "5 min read"),
    ])
}

pub fn generic(title: &str) -> Node {
    screen(vec![
        row_between(vec![iconc("menu", 24.0, "primary_text"), avatar("ME", 36.0)]),
        col(8.0, vec![bold(txt(title, "headline_medium")), txtc("A fresh screen to shape with prompts or the properties panel.", "body_medium", "secondary_text")]),
        img(200.0),
        card_pad(16.0, vec![list_row("star", "First item", "Short description", iconc("forward", 16.0, "secondary_text"))]),
        card_pad(16.0, vec![list_row("bolt", "Second item", "Short description", iconc("forward", 16.0, "secondary_text"))]),
        btn_full("Continue"),
    ])
}

pub fn blank() -> Node {
    screen(vec![])
}

pub fn title_from_prompt(prompt: &str) -> String {
    let words: Vec<String> = prompt
        .split_whitespace()
        .filter(|w| w.len() > 2)
        .take(3)
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect();
    if words.is_empty() {
        "New Screen".into()
    } else {
        words.join(" ")
    }
}

/// Create frames for a prompt (one, or several when the prompt names several screens).
pub fn frames_for_prompt(prompt: &str, desktop: bool) -> Vec<(String, Node)> {
    let l = prompt.to_lowercase();
    let mut out = Vec::new();
    // several named screens: "login, dashboard and settings"
    for part in l.split(|c| c == ',' || c == '+' || c == ';').flat_map(|s| s.split(" and ")).flat_map(|s| s.split(" et ")) {
        if let Some(t) = pick_template(part) {
            if !out.iter().any(|(k, _): &(String, Node)| k == t.title) {
                out.push((t.title.to_string(), build(t.key, desktop)));
            }
        }
    }
    if out.is_empty() {
        let title = title_from_prompt(prompt);
        let body = generic(&title);
        out.push((title, if desktop { desktopify(body) } else { body }));
    }
    out
}

pub fn hue_from_prompt(prompt: &str) -> Option<f32> {
    let l = prompt.to_lowercase();
    let table: &[(&[&str], f32)] = &[
        (&["green", "vert", "nature", "eco"], 145.0),
        (&["blue", "bleu", "ocean"], 222.0),
        (&["red", "rouge"], 356.0),
        (&["orange", "warm"], 24.0),
        (&["purple", "violet"], 268.0),
        (&["pink", "rose"], 330.0),
        (&["teal", "turquoise", "cyan"], 185.0),
        (&["yellow", "jaune", "gold"], 46.0),
    ];
    for (words, hue) in table {
        if words.iter().any(|w| l.contains(w)) {
            return Some(*hue);
        }
    }
    None
}

pub fn wants_dark(prompt: &str) -> Option<bool> {
    let l = prompt.to_lowercase();
    if ["dark", "sombre", "night", "noir", "darker"].iter().any(|w| l.contains(w)) {
        Some(true)
    } else if ["light mode", "lighter", "clair", "bright"].iter().any(|w| l.contains(w)) {
        Some(false)
    } else {
        None
    }
}

/// Apply a local edit prompt to one frame. Returns a short note about what changed.
pub fn edit_frame(prompt: &str, frame: &mut Frame, theme: &mut Theme, dark: &mut bool, selected: Option<u64>) -> String {
    let l = prompt.to_lowercase();
    let mut notes = Vec::new();
    if let Some(d) = wants_dark(&l) {
        *dark = d;
        notes.push(if d { "dark mode" } else { "light mode" });
    }
    if let Some(h) = hue_from_prompt(&l) {
        theme.tint(h);
        notes.push("brand colours");
    }
    let scale_r = if ["rounder", "rounded", "round", "arrondi"].iter().any(|w| l.contains(w)) {
        Some(1.6)
    } else if ["sharp", "square", "carré", "angular"].iter().any(|w| l.contains(w)) {
        Some(0.3)
    } else {
        None
    };
    if let Some(s) = scale_r {
        frame.root.walk_mut(&mut |n| {
            if n.props.radius > 0.0 && n.props.radius < 1000.0 {
                n.props.radius = (n.props.radius * s + if s > 1.0 { 4.0 } else { 0.0 }).round();
            }
        });
        notes.push("corner radius");
    }
    let scale_t = if ["bigger", "larger", "plus grand", "huge"].iter().any(|w| l.contains(w)) {
        Some(1.15)
    } else if ["smaller", "plus petit", "tiny"].iter().any(|w| l.contains(w)) {
        Some(0.88)
    } else {
        None
    };
    if let Some(s) = scale_t {
        let th = theme.clone();
        frame.root.walk_mut(&mut |n| {
            if matches!(n.kind, Kind::Text | Kind::Button | Kind::Chip | Kind::Badge) {
                let base = if n.props.font_size > 0.0 { n.props.font_size } else { th.text_style(&n.props.text_style).size };
                n.props.font_size = (base * s).round();
            }
        });
        notes.push("text size");
    }
    let scale_s = if ["airy", "more space", "spacious", "breathe", "espace"].iter().any(|w| l.contains(w)) {
        Some(1.4)
    } else if ["compact", "denser", "tighter", "dense"].iter().any(|w| l.contains(w)) {
        Some(0.7)
    } else {
        None
    };
    if let Some(s) = scale_s {
        frame.root.walk_mut(&mut |n| {
            n.props.gap = (n.props.gap * s).round();
            for v in n.props.padding.iter_mut() {
                *v = (*v * s).round();
            }
        });
        notes.push("spacing");
    }
    if l.contains("shadow") || l.contains("ombre") {
        let none = l.contains("no shadow") || l.contains("flat") || l.contains("sans ombre");
        frame.root.walk_mut(&mut |n| {
            if n.name == "Card" || n.name == "Featured" || n.name.ends_with("Card") {
                n.props.shadow = if none { "none".into() } else { "lg".into() };
                if !none {
                    n.props.border_width = 0.0;
                }
            }
        });
        notes.push("shadows");
    }
    if (l.contains("remove") || l.contains("delete") || l.contains("supprime")) && selected.is_some() {
        if let Some(id) = selected {
            if frame.root.remove(id).is_some() {
                notes.push("removed the selected layer");
            }
        }
    }
    let adds: &[(&[&str], fn() -> Node, &str)] = &[
        (&["add button", "ajoute un bouton", "add a button"], || btn_full("Continue"), "button"),
        (&["add image", "add a photo", "add photo", "ajoute une image", "add an image"], || img(180.0), "image"),
        (&["add chart", "add a chart", "graph", "graphique"], || card_pad(18.0, vec![bold(txt("Trend", "title_small")), Node::new(Kind::LineChart).with(|p| p.filled_chart = true)]), "chart"),
        (&["add card", "add a card", "ajoute une carte"], || card_pad(16.0, vec![bold(txt("New card", "title_small")), txtc("Describe this card here.", "body_small", "secondary_text")]), "card"),
        (&["add text", "add a title", "add title", "add heading", "ajoute un titre"], || bold(txt("New heading", "title_large")), "text"),
        (&["add search", "search bar"], || field("Search…", "search"), "search field"),
        (&["add list", "add items"], || card_pad(16.0, vec![list_row("star", "List item", "Supporting text", iconc("forward", 16.0, "secondary_text")), divider(), list_row("bolt", "List item", "Supporting text", iconc("forward", 16.0, "secondary_text"))]), "list"),
    ];
    for (words, make, what) in adds {
        if words.iter().any(|w| l.contains(w)) {
            let n = make();
            let target = selected
                .and_then(|id| frame.root.find(id).map(|n| (id, n.kind.is_layout())))
                .filter(|(_, layout)| *layout)
                .map(|(id, _)| id)
                .unwrap_or(frame.root.id);
            let target = if target == frame.root.id { find_content_column(&frame.root) } else { target };
            if let Some(t) = frame.root.find_mut(target) {
                t.children.push(n);
            }
            notes.push(what);
        }
    }
    if notes.is_empty() {
        if let Some(t) = pick_template(&l) {
            let mut root = build(t.key, frame.is_desktop());
            root.props.width = Size::Fill;
            root.props.height = Size::Fill;
            frame.root = root;
            frame.name = t.title.to_string();
            return format!("Regenerated the screen as “{}”.", t.title);
        }
        return "No offline rule matched. Try words like “darker”, “rounder”, “add a button”, “add chart”, a colour, or a screen type — or add an AI key in Settings.".into();
    }
    format!("Updated {}.", notes.join(", "))
}

fn find_content_column(root: &Node) -> u64 {
    // desktop shell: the Main column; mobile: the screen itself
    if root.kind == Kind::Row {
        if let Some(m) = root.children.iter().find(|c| c.name == "Main") {
            return m.id;
        }
    }
    root.id
}

// ------------------------------------------------------------------ sample component

pub fn sample_component() -> Component {
    let symbol = bold(txt("{symbol}", "title_medium"));
    let name = txtc("{name}", "body_small", "secondary_text");
    let line = Node::new(Kind::LineChart)
        .named("LineChart")
        .with(|p| {
            p.width = Size::Fixed(90.0);
            p.height = Size::Fixed(34.0);
            p.color = "success".into();
            p.values = vec![10.0, 12.0, 11.0, 14.0, 13.0, 16.0, 15.0, 18.0];
        });
    let bars = Node::new(Kind::BarChart)
        .named("BarChart")
        .with(|p| {
            p.width = Size::Fixed(90.0);
            p.height = Size::Fixed(34.0);
            p.color = "success".into();
            p.radius = 2.0;
            p.visible = false;
            p.values = vec![10.0, 12.0, 11.0, 14.0, 13.0, 16.0, 15.0, 18.0];
        });
    let price = bold(txt("{price}", "title_medium"));
    let change = badge("{change}", true).with(|p| {
        p.width = Size::Fixed(96.0);
        p.radius = 4.0;
    });
    let (line_id, bars_id, change_id) = (line.id, bars.id, change.id);
    let root = Node::new(Kind::Container)
        .named("Container")
        .with(|p| {
            p.width = Size::Fixed(330.0);
            p.padding = [24.0, 28.0, 24.0, 20.0];
            p.radius = 12.0;
        })
        .child(
            col(
                16.0,
                vec![
                    row(vec![
                        fillw(hug_col(2.0, vec![symbol, name])).named("Expanded"),
                        Node::new(Kind::Stack)
                            .named("Stack")
                            .with(|p| {
                                p.width = Size::Hug;
                                p.height = Size::Hug;
                            })
                            .children(vec![line.clone(), bars.clone()]),
                        fillw(hug_col(4.0, vec![price, change.clone()]).with(|p| p.cross_align = CrossAlign::End)).named("Expanded"),
                    ])
                    .with(|p| p.gap = 16.0),
                    divider(),
                ],
            )
            .named("Column"),
        );
    let mut c = Component {
        bindings: Vec::new(),
        id: new_id(),
        name: "Stock Item".into(),
        root,
        params: vec![
            Param { name: "symbol".into(), preview: "NWND".into() },
            Param { name: "name".into(), preview: "Northwind Inc.".into() },
            Param { name: "price".into(), preview: "189.43".into() },
            Param { name: "change".into(), preview: "+1.24%".into() },
            Param { name: "chart_data".into(), preview: "10,12,11,14,13,16,15,18".into() },
        ],
        axes: vec![
            Axis { name: "Is Positive".into(), options: vec!["false".into(), "true".into()], default: 1, toggle: true },
            Axis { name: "Chart Type".into(), options: vec!["bar".into(), "line".into()], default: 1, toggle: false },
        ],
        overrides: Vec::new(),
    };
    // Is Positive = false → error colours
    let mut neg_badge = change.props.clone();
    neg_badge.fill = "error".into();
    neg_badge.color = "on_error".into();
    let mut neg_line = line.props.clone();
    neg_line.color = "error".into();
    c.overrides.push(Override { axis: 0, option: 0, node: change_id, props: neg_badge });
    c.overrides.push(Override { axis: 0, option: 0, node: line_id, props: neg_line });
    // Chart Type = bar → swap visibility
    let mut hide_line = line.props.clone();
    hide_line.visible = false;
    let mut show_bars = bars.props.clone();
    show_bars.visible = true;
    c.overrides.push(Override { axis: 1, option: 0, node: line_id, props: hide_line });
    c.overrides.push(Override { axis: 1, option: 0, node: bars_id, props: show_bars });
    c
}

/// A demo design with a few screens, used on first start and for screenshots.
#[allow(dead_code)]
pub fn demo_design(theme: Theme) -> Design {
    let mut d = Design::new("Northwind App", theme);
    for (key, title) in [("dashboard", "Dashboard"), ("music", "Now Playing"), ("settings", "Settings"), ("tasks", "Task List")] {
        let mut f = Frame::new(title, DEFAULT_PHONE, build(key, false));
        f.prompt = format!("A {} screen", title.to_lowercase());
        d.add_frame(f);
    }
    d.components.push(sample_component());
    d.prompts = vec!["A clean finance dashboard with a revenue chart".into(), "A dark music player".into()];
    d
}

// ------------------------------------------------------------------ the person's project
// The original opened on the person's own project "MediConnect". Its seven screens, its
// eighteen components and its theme were read out of the original itself (frame.implementation
// and component.node_query through its own script API, see tools/convert_original.py) and are
// shipped as data, so the rebuild shows exactly what the original holds instead of a redraw.

const MEDICONNECT_JSON: &str = include_str!("../data/mediconnect_design.json");

/// The real MediConnect project, with fresh ids.
pub fn mediconnect_design() -> Design {
    let mut d: Design = serde_json::from_str(MEDICONNECT_JSON).expect("bundled MediConnect project");
    // give everything ids that cannot clash with designs already loaded
    let base = crate::model::new_id();
    let shift = |id: u64| if id == 0 { 0 } else { base + id };
    d.id = shift(d.id);
    for f in d.frames.iter_mut() {
        f.id = shift(f.id);
        f.root.walk_mut(&mut |n| {
            n.id = shift(n.id);
            if n.kind == Kind::Instance {
                n.props.component = shift(n.props.component);
            }
        });
    }
    for c in d.components.iter_mut() {
        c.id = shift(c.id);
        c.root.walk_mut(&mut |n| {
            n.id = shift(n.id);
            if n.kind == Kind::Instance {
                n.props.component = shift(n.props.component);
            }
        });
        for o in c.overrides.iter_mut() {
            o.node = shift(o.node);
        }
        for b in c.bindings.iter_mut() {
            b.node = shift(b.node);
        }
    }
    crate::model::bump_ids_past(d.max_id());
    d.updated = crate::model::now_secs();
    if d.generated_theme.is_none() {
        d.generated_theme = Some(d.theme.clone());
    }
    d
}
