use super::*;
use skia_safe::{CubicResampler, Data, Image as SkImage, SamplingOptions};

pub(super) const IMAGE_ASSET: u64 = 105;
pub(super) const FONT_ASSET: u64 = 141;
pub(super) const AUDIO_ASSET: u64 = 406;
pub(super) const FILE_ASSET_CONTENTS: u64 = 106;
pub(super) const MESH_VERTEX: u64 = 108;
pub(super) const CONTOUR_MESH_VERTEX: u64 = 111;

pub struct Asset {
    pub(super) kind: u64,
    pub(super) props: HashMap<u64, Prop>,
    pub(super) bytes: Option<Arc<Vec<u8>>>,
    image: OnceLock<Option<SkImage>>,
    font: OnceLock<Option<Arc<super::text::HbFont>>>,
}

#[derive(Default)]
pub struct Assets {
    pub(super) list: Vec<Asset>,
    pub(super) index: Vec<usize>,
}

impl Assets {
    pub(super) fn add(&mut self, kind: u64, props: HashMap<u64, Prop>) -> Option<usize> {
        let id = uint_of(&props, 204, 0);
        if let Some(i) = self.list.iter().position(|a| uint_of(&a.props, 204, 0) == id) {
            self.index.push(i);
            return None;
        }
        self.list.push(Asset { kind, props, bytes: None, image: OnceLock::new(), font: OnceLock::new() });
        self.index.push(self.list.len() - 1);
        Some(self.list.len() - 1)
    }

    pub(super) fn referenced(&self, asset_id: i64) -> Option<&Asset> {
        self.list.get(*self.index.get(usize::try_from(asset_id).ok()?)?)
    }
}

impl Asset {
    pub(super) fn cdn_url(&self) -> Option<String> {
        if self.bytes.is_some() {
            return None;
        }
        let uuid = match self.props.get(&359) {
            Some(Prop::Bytes(b)) if !b.is_empty() => b.clone(),
            _ => return None,
        };
        if uuid.len() < 16 {
            return None;
        }
        let order = [3, 2, 1, 0, 5, 4, 7, 6, 9, 8, 15, 14, 13, 12, 11, 10];
        let hex: Vec<String> = order.iter().map(|i| format!("{:02x}", uuid[*i])).collect();
        let uuid = format!("{}-{}-{}-{}-{}", hex[0..4].concat(), hex[4..6].concat(), hex[6..8].concat(), hex[8..10].concat(), hex[10..16].concat());
        let mut url = match self.props.get(&362) {
            Some(Prop::Str(s)) => s.clone(),
            _ => String::new(),
        };
        if !url.ends_with('/') {
            url.push('/');
        }
        Some(url + &uuid)
    }

    pub(super) fn data(&self) -> Option<Arc<Vec<u8>>> {
        if let Some(b) = &self.bytes {
            return Some(b.clone());
        }
        cdn(&self.cdn_url()?)
    }

    pub(super) fn font(&self) -> Option<Arc<super::text::HbFont>> {
        if let Some(f) = self.font.get() {
            return f.clone();
        }
        let bytes = self.data()?;
        let font = super::text::HbFont::decode(&bytes);
        self.font.get_or_init(|| font).clone()
    }

    pub(super) fn image(&self) -> Option<SkImage> {
        if let Some(i) = self.image.get() {
            return i.clone();
        }
        let bytes = self.data()?;
        let image = SkImage::from_encoded(Data::new_copy(&bytes)).and_then(|i| i.make_raster_image(None, None));
        self.image.get_or_init(|| image).clone()
    }
}

enum Download {
    Loading,
    Done(Option<Arc<Vec<u8>>>),
}

fn downloads() -> &'static Mutex<HashMap<String, Download>> {
    static D: OnceLock<Mutex<HashMap<String, Download>>> = OnceLock::new();
    D.get_or_init(Default::default)
}

static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(super) fn generation() -> u64 {
    GENERATION.load(std::sync::atomic::Ordering::Relaxed)
}

static REPAINT: Mutex<Option<egui::Context>> = Mutex::new(None);

pub(super) fn set_repaint(ctx: &egui::Context) {
    if let Ok(mut r) = REPAINT.lock() {
        if r.is_none() {
            *r = Some(ctx.clone());
        }
    }
}

fn cdn(url: &str) -> Option<Arc<Vec<u8>>> {
    let served = crate::render::media::test_network_file(url);
    if cfg!(test) && served.is_none() {
        return None;
    }
    let mut d = downloads().lock().ok()?;
    match d.get(url) {
        Some(Download::Done(b)) => return b.clone(),
        Some(Download::Loading) => return None,
        None => {}
    }
    d.insert(url.to_string(), Download::Loading);
    let url = url.to_string();
    std::thread::spawn(move || {
        let bytes = match served {
            Some(file) => std::fs::read(file).ok(),
            None => fullapp_platform::http::get_asset(&url, std::time::Duration::from_secs(20))
                .ok()
                .and_then(|response| response.error_for_status().ok())
                .and_then(|response| fullapp_platform::http::read_limited(response, 32 * 1024 * 1024).ok()),
        };
        if let Ok(mut d) = downloads().lock() {
            d.insert(url, Download::Done(bytes.map(Arc::new)));
        }
        GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if let Some(ctx) = REPAINT.lock().ok().and_then(|r| r.clone()) {
            ctx.request_repaint();
        }
    });
    None
}

fn high() -> SamplingOptions {
    SamplingOptions::from(CubicResampler::mitchell())
}

impl Scene<'_> {
    fn mesh(&self, image: usize) -> Option<usize> {
        let m = self.children[image].iter().rev().copied().find(|c| self.pose.kind(*c) == Some(MESH))?;
        let n = self.mesh_vertices(m).len();
        let t = triangles(&self.pose, m);
        (t.len() % 3 == 0 && t.iter().all(|i| (*i as usize) < n)).then_some(m)
    }

    fn mesh_vertices(&self, mesh: usize) -> Vec<usize> {
        self.children[mesh].iter().copied().filter(|c| matches!(self.pose.kind(*c), Some(MESH_VERTEX) | Some(CONTOUR_MESH_VERTEX))).collect()
    }

    fn mesh_skin(&self, mesh: usize) -> Option<usize> {
        self.children[mesh].iter().rev().copied().find(|c| self.pose.kind(*c) == Some(SKIN))
    }

    pub(super) fn image_size(&self, id: usize) -> Option<(f64, f64)> {
        let asset = self.pose.board.assets.referenced(self.pose.uint(id, 206, -1))?;
        match asset.image() {
            Some(i) => Some((i.width() as f64, i.height() as f64)),
            None => Some((num_of(&asset.props, 208, 0.0), num_of(&asset.props, 207, 0.0))),
        }
    }

    pub(super) fn draw_image(&self, canvas: &skia_safe::Canvas, id: usize) {
        let Some(asset) = self.pose.board.assets.referenced(self.pose.uint(id, 206, -1)) else { return };
        if asset.kind != IMAGE_ASSET {
            return;
        }
        let Some(image) = asset.image() else { return };
        let clips = self.clips(id);
        if !clips.is_empty() {
            canvas.save();
            for c in &clips {
                canvas.clip_path(c, ClipOp::Intersect, true);
            }
        }
        let mut paint = Paint::default();
        paint.set_color(Color::from_argb(alpha(self.opacity[id]) as u8, 0, 0, 0));
        paint.set_anti_alias(true);
        if let Some(mode) = blend_mode(self.pose.uint(id, 23, 3)) {
            paint.set_blend_mode(mode);
        }
        let (w, h) = (image.width() as f64, image.height() as f64);
        let mesh = self.mesh(id).filter(|m| !triangles(&self.pose, *m).is_empty());
        let skin = mesh.and_then(|m| self.mesh_skin(m));
        let transform = if skin.is_some() { IDENTITY } else { self.world[id] };
        canvas.save();
        canvas.concat(&sk_matrix(transform));
        match mesh {
            None => {
                let (ox, oy) = (self.pose.num(id, 380, 0.5), self.pose.num(id, 381, 0.5));
                canvas.draw_image_with_sampling_options(&image, Point::new((-w * ox) as f32, (-h * oy) as f32), high(), Some(&paint));
            }
            Some(m) => {
                let mut positions = vec![];
                let mut uvs = vec![];
                for v in self.mesh_vertices(m) {
                    let pos = (self.pose.num(v, 24, 0.0), self.pose.num(v, 25, 0.0));
                    let pos = match skin {
                        Some(s) => self.deformed(straight(pos.0, pos.1, 0.0), v, s).pos,
                        None => pos,
                    };
                    positions.push(Point::new(st(pos.0) as f32, st(pos.1) as f32));
                    uvs.push(Point::new(self.pose.num(v, 215, 0.0) as f32, self.pose.num(v, 216, 0.0) as f32));
                }
                let indices = triangles(&self.pose, m);
                let mut builder = skia_safe::vertices::Builder::new(
                    skia_safe::vertices::VertexMode::Triangles,
                    positions.len(),
                    indices.len(),
                    skia_safe::vertices::BuilderFlags::HAS_TEX_COORDS,
                );
                builder.positions().copy_from_slice(&positions);
                if let Some(t) = builder.tex_coords() {
                    t.copy_from_slice(&uvs);
                }
                if let Some(i) = builder.indices() {
                    i.copy_from_slice(&indices);
                }
                let vertices = builder.detach();
                let local = Matrix::scale(((1.0 / w) as f32, (1.0 / h) as f32));
                if let Some(shader) = image.to_shader((TileMode::Clamp, TileMode::Clamp), high(), Some(&local)) {
                    paint.set_shader(shader);
                    canvas.draw_vertices(&vertices, BlendMode::SrcOver, &paint);
                }
            }
        }
        canvas.restore();
        if !clips.is_empty() {
            canvas.restore();
        }
    }
}

fn triangles(pose: &Pose, mesh: usize) -> Vec<u16> {
    let Some(Prop::Bytes(b)) = pose.vals.get(mesh).and_then(|p| p.get(&223)) else { return vec![] };
    let mut out = vec![];
    let (mut v, mut shift) = (0u64, 0u32);
    for &c in b.iter() {
        if shift < 64 {
            v |= u64::from(c & 0x7f) << shift;
        }
        shift += 7;
        if c < 0x80 {
            out.push(v as u16);
            v = 0;
            shift = 0;
        }
    }
    out
}
