use egui::{Context, Id, LayerId, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub layer: LayerId,
    pub start: usize,
    pub end: usize,
    pub rect: Rect,
}

impl Span {
    pub fn contains(&self, layer: LayerId, index: usize) -> bool {
        self.layer == layer && (self.start..self.end).contains(&index)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exempt {
    pass: u64,
    spans: Vec<Span>,
    holes: Vec<Span>,
}

impl Exempt {
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    pub fn covers(&self, layer: LayerId, index: usize) -> bool {
        self.spans.iter().any(|span| span.contains(layer, index)) && !self.holes.iter().any(|hole| hole.contains(layer, index))
    }

    pub fn covers_rect(&self, rect: Rect) -> bool {
        let inside = |span: &Span| span.rect.is_positive() && span.rect.expand(1.0).contains_rect(rect);
        self.spans.iter().any(inside) && !self.holes.iter().any(inside)
    }
}

fn key() -> Id {
    Id::new("fullapp_theme_exempt")
}

fn counts(ctx: &Context) -> Vec<(LayerId, usize)> {
    let layers: Vec<LayerId> = ctx.memory(|memory| memory.layer_ids().collect());
    ctx.graphics(|graphics| layers.iter().map(|layer| (*layer, graphics.get(*layer).map_or(0, |list| list.next_idx().0))).collect())
}

fn painted<R>(ctx: &Context, hole: bool, only: Option<LayerId>, paint: impl FnOnce() -> R) -> R {
    let before = counts(ctx);
    let out = paint();
    let after = counts(ctx);
    let ranges: Vec<(LayerId, usize, usize)> = after
        .into_iter()
        .filter_map(|(layer, end)| {
            let start = before.iter().find(|(seen, _)| *seen == layer).map_or(0, |(_, count)| *count);
            (end > start && only.is_none_or(|only| only == layer)).then_some((layer, start, end))
        })
        .collect();
    let spans: Vec<Span> = ctx.graphics(|graphics| {
        ranges
            .iter()
            .map(|(layer, start, end)| {
                let rect = graphics.get(*layer).map_or(Rect::NOTHING, |list| {
                    list.all_entries().skip(*start).take(end - start).fold(Rect::NOTHING, |rect, clipped| rect.union(clipped.shape.visual_bounding_rect()))
                });
                Span { layer: *layer, start: *start, end: *end, rect }
            })
            .collect()
    });
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        let exempt = data.get_temp_mut_or_default::<Exempt>(key());
        if exempt.pass != pass {
            *exempt = Exempt { pass, ..Exempt::default() };
        }
        if hole {
            exempt.holes.extend(spans);
        } else {
            exempt.spans.extend(spans);
        }
    });
    out
}

pub fn themed<R>(ctx: &Context, paint: impl FnOnce() -> R) -> R {
    painted(ctx, false, None, paint)
}

pub fn themed_on<R>(ctx: &Context, layer: LayerId, paint: impl FnOnce() -> R) -> R {
    painted(ctx, false, Some(layer), paint)
}

pub fn plain<R>(ctx: &Context, paint: impl FnOnce() -> R) -> R {
    painted(ctx, true, None, paint)
}

fn recorded(ctx: &Context, pass: u64) -> Exempt {
    ctx.data(|data| data.get_temp::<Exempt>(key())).filter(|exempt| exempt.pass == pass).unwrap_or_default()
}

pub fn exempt(ctx: &Context) -> Exempt {
    recorded(ctx, ctx.cumulative_pass_nr())
}

pub fn exempt_of_last_pass(ctx: &Context) -> Exempt {
    recorded(ctx, ctx.cumulative_pass_nr().saturating_sub(1))
}
