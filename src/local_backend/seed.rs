//! Sample data for the local backend, made from the template's schemas so that its lists, its detail pages and its
//! profile have something to show: each collection (Firestore) or table (Supabase) gets a few records whose values
//! fit their fields' names and types (a `meal_name` is a dish, a `price` an amount, a `photo_url` a picture, a
//! `created_time` a recent date, a reference to `users` the demonstration account), and the demonstration account
//! (`demo@fullapp.dev`) exists with its users document. Each account created later in the app gets its own records too
//! ([`Adopter`]): the lists filtered on the signed-in user aren't empty for it either.

use super::emulators::{Suite, SUITE_PROJECT};
use crate::model::{Project, VarType, Variable};
use std::collections::BTreeMap;

/// Bumped when the sample data changes: a project seeded with an older version is seeded again (its own records kept).
pub const VERSION: u32 = 4;
const PER_COLLECTION: usize = 8;
/// Where the template's references are kept: « collection.field » → the referenced collection.
pub const REFS: &str = "local.firebase_refs";
/// The template's own example values (FlutterFlow's `mostRecentInputValue` of a widget showing a document's field):
/// field → values.
pub const EXAMPLES: &str = "local.examples";
const MARKERS: &str = "_fullapp_local";

/// A value, before it is written for Firestore or for Supabase.
#[derive(Clone, Debug, PartialEq)]
pub enum Sample {
    Null,
    Str(String),
    Int(i64),
    Num(f64),
    Bool(bool),
    /// RFC 3339.
    Time(String),
    /// A document: its collection and id.
    Ref(String, String),
    Geo(f64, f64),
    List(Vec<Sample>),
    Map(Vec<(String, Sample)>),
}

impl Sample {
    /// Firestore's REST form (`{"stringValue": …}`), references in project `project`.
    pub fn firestore(&self, project: &str) -> serde_json::Value {
        use serde_json::json;
        match self {
            Sample::Null => json!({ "nullValue": null }),
            Sample::Str(s) => json!({ "stringValue": s }),
            Sample::Int(i) => json!({ "integerValue": i.to_string() }),
            Sample::Num(n) => json!({ "doubleValue": n }),
            Sample::Bool(b) => json!({ "booleanValue": b }),
            Sample::Time(t) => json!({ "timestampValue": t }),
            Sample::Ref(c, id) => json!({ "referenceValue": format!("projects/{project}/databases/(default)/documents/{c}/{id}") }),
            Sample::Geo(lat, lng) => json!({ "geoPointValue": { "latitude": lat, "longitude": lng } }),
            Sample::List(v) => json!({ "arrayValue": { "values": v.iter().map(|x| x.firestore(project)).collect::<Vec<_>>() } }),
            Sample::Map(fields) => json!({ "mapValue": { "fields": fields.iter().map(|(k, v)| (k.clone(), v.firestore(project))).collect::<serde_json::Map<_, _>>() } }),
        }
    }

    /// Plain JSON (a Supabase row).
    pub fn json(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Sample::Null => serde_json::Value::Null,
            Sample::Str(s) | Sample::Time(s) => json!(s),
            Sample::Int(i) => json!(i),
            Sample::Num(n) => json!(n),
            Sample::Bool(b) => json!(b),
            Sample::Ref(_, id) => json!(id),
            Sample::Geo(lat, lng) => json!(format!("{lat}, {lng}")),
            Sample::List(v) => json!(v.iter().map(Sample::json).collect::<Vec<_>>()),
            Sample::Map(fields) => json!(fields.iter().map(|(k, v)| (k.clone(), v.json())).collect::<serde_json::Map<_, _>>()),
        }
    }
}

// ---------------------------------------------------------------- the words

fn names(json: &str) -> Vec<String> {
    serde_json::from_str(json).unwrap_or_default()
}

thread_local! {
    static FIRST: Vec<String> = names(include_str!("../sample_first_names.json"));
    static LAST: Vec<String> = names(include_str!("../sample_last_names.json"));
}

fn pick<'a>(list: &'a [&'a str], i: usize) -> &'a str {
    list[i % list.len()]
}

fn person(i: usize) -> String {
    let first = FIRST.with(|f| f.get((i * 7 + 3) % f.len().max(1)).cloned().unwrap_or_else(|| "Alex".into()));
    let last = LAST.with(|l| l.get((i * 11 + 5) % l.len().max(1)).cloned().unwrap_or_else(|| "Morgan".into()));
    format!("{first} {last}")
}

/// The template's domain, from a collection's or a field's name.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Domain {
    Food,
    Product,
    Place,
    Course,
    Event,
    Job,
    Media,
    Music,
    Book,
    Task,
    Post,
    Shop,
    Health,
    Workout,
    Travel,
    Company,
    Vehicle,
    Pet,
    Quiz,
    Person,
    Message,
    Other,
}

const DOMAINS: &[(Domain, &[&str])] = &[
    (Domain::Food, &["meal", "recipe", "food", "dish", "menu", "ingredient", "snack", "drink", "coffee", "pizza", "order"]),
    (Domain::Product, &["product", "item", "cart", "sneaker", "shoe", "cloth", "fashion", "stock", "inventory", "gadget"]),
    (Domain::Place, &["hotel", "room", "property", "apartment", "house", "home", "listing", "estate", "rental", "booking", "space"]),
    (Domain::Course, &["course", "lesson", "class", "tutorial", "module", "lecture", "chapter"]),
    (Domain::Event, &["event", "meetup", "concert", "ticket", "appointment", "session", "schedule"]),
    (Domain::Job, &["job", "career", "vacanc", "position", "applicant"]),
    (Domain::Media, &["movie", "film", "show", "video", "episode", "series", "stream"]),
    (Domain::Music, &["song", "music", "track", "album", "playlist", "podcast", "artist", "audio"]),
    (Domain::Book, &["book", "novel", "author", "library", "read"]),
    (Domain::Task, &["task", "todo", "project", "habit", "goal", "note", "reminder", "plan"]),
    (Domain::Post, &["post", "article", "news", "blog", "story", "feed", "thread", "tweet"]),
    (Domain::Shop, &["restaurant", "cafe", "shop", "store", "vendor", "seller", "merchant", "business"]),
    (Domain::Health, &["doctor", "patient", "clinic", "medic", "health", "therap", "specialist"]),
    (Domain::Workout, &["workout", "exercise", "fitness", "training", "yoga", "meditation"]),
    (Domain::Travel, &["trip", "travel", "destination", "place", "city", "tour", "flight", "location", "ride"]),
    (Domain::Company, &["company", "brand", "client", "customer", "lead", "deal", "crm", "team"]),
    (Domain::Vehicle, &["car", "vehicle", "bike", "driver", "fleet"]),
    (Domain::Pet, &["pet", "animal", "dog", "cat", "adopt", "reptile", "breed"]),
    (Domain::Quiz, &["quiz", "question", "answer", "test", "exam", "trivia"]),
    (Domain::Message, &["message", "chat", "comment", "review", "feedback", "notification", "support"]),
    (Domain::Person, &["user", "profile", "member", "friend", "contact", "people", "staff", "employee", "student", "teacher"]),
];

fn domain_of(text: &str) -> Domain {
    let t = text.to_lowercase();
    DOMAINS.iter().find(|(_, words)| words.iter().any(|w| t.contains(w))).map(|(d, _)| *d).unwrap_or(Domain::Other)
}

fn titles(d: Domain) -> &'static [&'static str] {
    match d {
        Domain::Food => &["Grilled Chicken Salad", "Avocado Toast", "Salmon Poke Bowl", "Mushroom Risotto", "Greek Yogurt Parfait", "Spicy Tofu Stir-Fry", "Margherita Pizza", "Berry Smoothie Bowl", "Beef Tacos", "Lentil Soup"],
        Domain::Product => &["Wireless Headphones", "Leather Backpack", "Running Sneakers", "Smart Watch", "Ceramic Mug", "Linen Shirt", "Desk Lamp", "Bluetooth Speaker", "Sunglasses", "Water Bottle"],
        Domain::Place => &["Seaside Villa", "Downtown Loft", "Mountain Cabin", "Garden Apartment", "Lakeview Suite", "Modern Studio", "Family House", "Penthouse Suite", "Cozy Cottage", "Beach Bungalow"],
        Domain::Course => &["Intro to Design", "Flutter Basics", "Photography 101", "Public Speaking", "Data Analysis", "Creative Writing", "Spanish for Beginners", "Personal Finance", "UX Research", "Mobile Marketing"],
        Domain::Event => &["Summer Music Festival", "Tech Meetup", "Yoga in the Park", "Art Gallery Opening", "Startup Pitch Night", "Food Truck Friday", "Charity Run", "Book Club", "Design Workshop", "Wine Tasting"],
        Domain::Job => &["Product Designer", "Mobile Developer", "Marketing Manager", "Data Analyst", "Customer Success Lead", "Content Writer", "Sales Executive", "QA Engineer", "Project Manager", "HR Specialist"],
        Domain::Media => &["The Last Horizon", "City of Lights", "Midnight Express", "Silent Waters", "The Long Road", "Ocean Hearts", "Neon Dreams", "Lost in Time", "The Garden", "Northern Star"],
        Domain::Music => &["Golden Hour", "Midnight Drive", "Ocean Eyes", "Summer Rain", "Electric Love", "Paper Planes", "Blue Skies", "Wildflower", "Night Owl", "Slow Dance"],
        Domain::Book => &["The Silent Garden", "Atlas of Tomorrow", "A Quiet Storm", "The Map Maker", "Letters from Home", "The Glass Tower", "Morning Light", "River of Stars", "The Last Chapter", "Small Wonders"],
        Domain::Task => &["Prepare weekly report", "Call the supplier", "Review design mockups", "Plan team offsite", "Update the website", "Book dentist appointment", "Send invoices", "Organize workspace", "Read 20 pages", "Morning run"],
        Domain::Post => &["10 Tips for Better Sleep", "Our Summer Collection Is Here", "How We Built Our App", "A Weekend in Lisbon", "The Future of Remote Work", "Meet the Team", "5 Easy Healthy Recipes", "Behind the Scenes", "Community Highlights", "What's New This Month"],
        Domain::Shop => &["The Corner Café", "Blue Bottle Bakery", "Green Leaf Market", "Urban Threads", "Sunset Grill", "Daily Grind Coffee", "Fresh & Co", "The Book Nook", "Bella Pasta", "Golden Spoon"],
        Domain::Health => &["General Checkup", "Dental Cleaning", "Physiotherapy", "Eye Exam", "Nutrition Consult", "Cardiology Visit", "Skin Care Session", "Blood Test", "Therapy Session", "Vaccination"],
        Domain::Workout => &["Morning Yoga Flow", "HIIT Blast", "Full Body Strength", "Core Crusher", "5K Run", "Mobility Routine", "Pilates Basics", "Upper Body Burn", "Leg Day", "Evening Stretch"],
        Domain::Travel => &["Paris", "Kyoto", "Lisbon", "New York", "Cape Town", "Barcelona", "Bali", "Reykjavik", "Marrakech", "Sydney"],
        Domain::Company => &["Acme Corp", "Northwind Traders", "Blue Ocean Labs", "Summit Partners", "Brightside Media", "Greenfield Inc", "Nova Systems", "Pioneer Group", "Atlas Ventures", "Horizon Studio"],
        Domain::Vehicle => &["Tesla Model 3", "Toyota Corolla", "Honda Civic", "BMW X5", "Ford Mustang", "Audi A4", "Vespa Primavera", "Trek Mountain Bike", "Mini Cooper", "Volvo XC60"],
        Domain::Pet => &["Bella", "Max", "Luna", "Charlie", "Milo", "Coco", "Rocky", "Daisy", "Oliver", "Ruby"],
        Domain::Quiz => &["What is the capital of France?", "How many planets are in our solar system?", "Who painted the Mona Lisa?", "What is 12 × 8?", "Which ocean is the largest?", "What gas do plants absorb?", "Who wrote Hamlet?", "What is the boiling point of water?", "Which country has the most people?", "What is the fastest land animal?"],
        Domain::Message => &["Thanks, that works for me!", "See you tomorrow at 10.", "Great job on the release 🎉", "Can you send me the details?", "I loved it, five stars.", "Is it still available?", "Your order is on its way.", "Let's catch up this week.", "Welcome aboard!", "Happy to help."],
        Domain::Person | Domain::Other => &[],
    }
}

const SENTENCES: &[&str] = &[
    "A fresh favourite, simple and full of flavour.",
    "Carefully selected for quality and everyday comfort.",
    "Perfect for a relaxed weekend or a busy weekday.",
    "Loved by our community for its attention to detail.",
    "Bright, modern and easy to enjoy.",
    "Made with care, ready when you are.",
    "A classic with a modern twist.",
    "Everything you need, nothing you don't.",
];
const CATEGORIES: &[&str] = &["Popular", "New", "Featured", "Essentials", "Trending", "Classic"];
const CITIES: &[&str] = &["Paris", "London", "New York", "Lisbon", "Tokyo", "Berlin", "Toronto", "Sydney"];
const STREETS: &[&str] = &["Market Street", "Oak Avenue", "Rue de Rivoli", "Elm Road", "Harbor Lane", "King Street", "Maple Drive", "Sunset Boulevard"];
const STATUSES: &[&str] = &["Active", "Pending", "Completed", "In progress"];
const COLORS: &[&str] = &["#4B39EF", "#39D2C0", "#EE8B60", "#249689", "#FF5963", "#F9CF58"];
const INGREDIENTS: &[&str] = &["Tomato", "Olive oil", "Garlic", "Basil", "Chicken", "Rice", "Spinach", "Lemon", "Avocado", "Feta"];
const ALLERGENS: &[&str] = &["Gluten", "Dairy", "Nuts", "Eggs", "Soy", "Shellfish"];
const DIETS: &[&str] = &["Vegetarian", "Vegan", "Keto", "Paleo", "Mediterranean", "Gluten-free"];
const TAGS: &[&str] = &["new", "popular", "sale", "eco", "premium", "local"];
const VIDEO: &str = "https://storage.googleapis.com/gtv-videos-bucket/sample/ForBiggerBlazes.mp4";
const AUDIO: &str = "https://www.soundhelix.com/examples/mp3/SoundHelix-Song-1.mp3";

fn title_case(s: &str) -> String {
    s.split(['_', '-', ' ']).filter(|w| !w.is_empty()).map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}

fn singular(name: &str) -> String {
    let t = title_case(name);
    if let Some(s) = t.strip_suffix("ies") { format!("{s}y") } else if t.ends_with("ss") { t } else { t.strip_suffix('s').map(str::to_string).unwrap_or(t) }
}

fn has(field: &str, words: &[&str]) -> bool {
    let f = field.to_lowercase();
    words.iter().any(|w| f.contains(w))
}

/// Days from now as RFC 3339 (`days` < 0: in the past).
pub fn date(days: f64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(1_795_000_000);
    let t = now + (days * 86_400.0) as i64;
    let (days_since, secs) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days_since + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:00Z", secs / 3600, (secs % 3600) / 60)
}

/// What a sample is made from: the project's structures and enums, the template's pictures, the users.
pub struct Context<'a> {
    pub project: &'a Project,
    pub images: Vec<String>,
    /// The users collection, and its documents' ids (the demonstration account's first).
    pub users: Option<(String, Vec<String>)>,
    pub refs: BTreeMap<String, String>,
    /// The template's example values by field.
    pub examples: BTreeMap<String, Vec<String>>,
    /// The ids of each collection's records.
    pub ids: BTreeMap<String, Vec<String>>,
}

impl<'a> Context<'a> {
    pub fn new(project: &'a Project) -> Self {
        let refs = serde_json::from_str(&crate::settings::get(project, REFS, "{}")).unwrap_or_default();
        let examples = serde_json::from_str(&crate::settings::get(project, EXAMPLES, "{}")).unwrap_or_default();
        Context { project, images: template_images(project), users: None, refs, examples, ids: BTreeMap::new() }
    }

    fn image(&self, salt: &str, i: usize) -> String {
        // The template's pictures first, then others (one picture repeated on every card looks broken).
        if i < self.images.len() {
            return self.images[(i + salt.len()) % self.images.len()].clone();
        }
        format!("https://picsum.photos/seed/{}{}/600/400", salt.to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), ""), i + 1)
    }

    /// The collection a reference field points to: the template's schema, else its name (`user`, `owner`… → users).
    fn target(&self, collection: &str, field: &Variable) -> Option<String> {
        if let Some(t) = self.refs.get(&format!("{collection}.{}", field.name)) {
            return Some(t.clone());
        }
        let users = self.users.as_ref().map(|(u, _)| u.clone());
        if has(&field.name, &["user", "owner", "author", "creator", "created_by", "member", "sender", "receiver", "customer", "driver", "host", "seller", "buyer", "friend", "follower", "liked", "participant"]) {
            return users;
        }
        let f = field.name.to_lowercase();
        self.project.collections.iter().map(|c| c.name.clone()).find(|c| {
            let c = c.to_lowercase();
            f.contains(c.trim_end_matches('s')) && c.len() > 2
        })
    }

    /// A value for `field` of record `i` of `collection`.
    pub fn value(&self, collection: &str, field: &Variable, i: usize, depth: usize) -> Sample {
        if field.is_list {
            let one = Variable { is_list: false, ..field.clone() };
            if field.ty == VarType::DocumentReference {
                // Lists of users (favourites, likes, members): the demonstration account in half of them.
                return Sample::List((0..2).map(|k| self.value(collection, &one, i + k * 3, depth)).filter(|s| *s != Sample::Null).collect());
            }
            if field.ty == VarType::String {
                let pool: &[&str] = if has(&field.name, &["ingredient"]) { INGREDIENTS } else if has(&field.name, &["allerg"]) { ALLERGENS } else if has(&field.name, &["diet"]) { DIETS } else if has(&field.name, &["tag", "keyword", "label"]) { TAGS } else { &[] };
                if !pool.is_empty() {
                    return Sample::List((0..3).map(|k| Sample::Str(pick(pool, i + k * 2).into())).collect());
                }
            }
            return Sample::List((0..3).map(|k| self.value(collection, &one, i * 3 + k, depth)).collect());
        }
        let name = field.name.as_str();
        // The template's own example for this field (its first records), when it is text.
        if let Some(example) = self.examples.get(name).and_then(|v| v.get(i)).filter(|_| matches!(field.ty, VarType::String | VarType::ImagePath)) {
            if field.ty == VarType::String || example.starts_with("http") {
                return Sample::Str(example.clone());
            }
        }
        let own = domain_of(name);
        let domain = if own == Domain::Other || (own == Domain::Person && !has(name, &["user", "author", "owner", "member"])) { domain_of(collection) } else { own };
        match field.ty {
            VarType::Integer => Sample::Int(self.number(name, i).round() as i64),
            VarType::Double => Sample::Num((self.number(name, i) * 100.0).round() / 100.0),
            VarType::Boolean => Sample::Bool(if has(name, &["deleted", "archived", "blocked", "banned", "hidden", "disabled"]) { false } else if has(name, &["active", "available", "verified", "enabled", "visible", "published", "open"]) { true } else { i % 2 == 0 }),
            VarType::DateTime => Sample::Time(if has(name, &["due", "start", "end", "event", "expire", "deadline", "until", "scheduled", "appointment", "booking"]) { date(1.0 + i as f64 * 2.5) } else if has(name, &["birth", "dob"]) { date(-365.0 * (24.0 + i as f64)) } else { date(-(i as f64) * 1.7 - 0.2) }),
            VarType::ImagePath => {
                if has(name, &["photo", "avatar", "profile", "picture"]) && (domain == Domain::Person || collection_is_users(self, collection)) {
                    Sample::Str(format!("https://i.pravatar.cc/300?img={}", (i * 7) % 70 + 1))
                } else {
                    Sample::Str(self.image(collection, i))
                }
            }
            VarType::VideoPath => Sample::Str(VIDEO.into()),
            VarType::AudioPath => Sample::Str(AUDIO.into()),
            VarType::Color => Sample::Str(pick(COLORS, i).into()),
            VarType::LatLng => Sample::Geo(48.8566 + (i as f64 * 0.013).sin() * 0.03, 2.3522 + (i as f64 * 0.017).cos() * 0.04),
            VarType::DocumentReference => match self.target(collection, field) {
                Some(target) => {
                    let ids = if Some(&target) == self.users.as_ref().map(|(u, _)| u) { self.users.as_ref().map(|(_, ids)| ids.clone()) } else { self.ids.get(&target).cloned() };
                    match ids.filter(|v| !v.is_empty()) {
                        // Users: the demonstration account owns the even records.
                        Some(ids) => Sample::Ref(target, ids[if i % 2 == 0 { 0 } else { i % ids.len() }].clone()),
                        None => Sample::Null,
                    }
                }
                None => Sample::Null,
            },
            VarType::Enum => {
                let values = self.project.enums.iter().find(|e| e.name == field.data_type).map(|e| e.values.clone()).unwrap_or_default();
                if values.is_empty() { Sample::Null } else { Sample::Str(values[i % values.len()].clone()) }
            }
            VarType::DataType if depth < 2 => {
                let fields = self.project.data_types.iter().find(|t| t.name == field.data_type).map(|t| t.fields.clone()).unwrap_or_default();
                Sample::Map(fields.iter().map(|f| (f.name.clone(), self.value(&field.data_type, f, i, depth + 1))).collect())
            }
            VarType::String | VarType::Json => Sample::Str(self.text(collection, name, domain, i)),
            _ => Sample::Null,
        }
    }

    fn number(&self, name: &str, i: usize) -> f64 {
        let k = i as f64;
        if has(name, &["price", "cost", "amount", "total", "fee", "salary", "budget", "balance", "revenue", "spent", "paid"]) { 4.99 + ((k * 13.7) % 120.0) }
        else if has(name, &["rating", "stars", "score"]) { 3.6 + (k * 0.27) % 1.4 }
        else if has(name, &["calorie", "kcal"]) { 180.0 + (k * 73.0) % 520.0 }
        else if has(name, &["percent", "progress", "discount"]) { 10.0 + (k * 17.0) % 80.0 }
        else if has(name, &["age"]) { 21.0 + (k * 5.0) % 40.0 }
        else if has(name, &["year"]) { 2018.0 + k % 8.0 }
        else if has(name, &["lat"]) { 48.85 + k * 0.01 }
        else if has(name, &["lng", "lon"]) { 2.35 + k * 0.01 }
        else if has(name, &["duration", "minute", "time", "length"]) { 10.0 + (k * 7.0) % 80.0 }
        else if has(name, &["index", "order", "position", "rank", "step", "level"]) { k + 1.0 }
        else { 1.0 + (k * 7.0 + 3.0) % 48.0 }
    }

    fn text(&self, collection: &str, name: &str, domain: Domain, i: usize) -> String {
        let n = name.to_lowercase();
        let person_name = || person(i + collection.len());
        if n == "uid" || n.ends_with("_uid") || n == "id" { return format!("{}-{}", collection.to_lowercase(), i + 1); }
        // Another record's identifier (`business_id`, `firestoreId`): an id of its own kind.
        if n.ends_with("_id") || (name.ends_with("Id") && name.len() > 2) {
            let kind = n.trim_end_matches("_id").trim_end_matches("id").replace('_', "-");
            return format!("{}-{}", if kind.is_empty() { "item" } else { kind.as_str() }, (i % 3) + 1);
        }
        if has(&n, &["barcode", "bar_code", "sku", "isbn", "code", "zip", "postal"]) { return format!("{}", 4_006_381_333_931u64 + i as u64 * 7_919); }
        if has(&n, &["email", "mail"]) { return format!("{}@example.com", person_name().to_lowercase().replace(' ', ".")); }
        if has(&n, &["phone", "mobile", "tel"]) { return format!("+1 555 01{:02}", (i * 7) % 100); }
        if has(&n, &["url", "link", "website", "site"]) && !has(&n, &["image", "photo", "img", "picture"]) { return format!("https://example.com/{}/{}", collection.to_lowercase(), i + 1); }
        if has(&n, &["image", "photo", "img", "picture", "avatar", "logo", "cover", "thumbnail", "banner", "icon"]) { return self.image(collection, i); }
        if has(&n, &["address", "street"]) { return format!("{} {}, {}", 10 + i * 7, pick(STREETS, i), pick(CITIES, i)); }
        if has(&n, &["city", "town"]) { return pick(CITIES, i).into(); }
        if has(&n, &["country"]) { return pick(&["France", "United Kingdom", "United States", "Portugal", "Japan", "Germany"], i).into(); }
        if has(&n, &["status", "state"]) { return pick(STATUSES, i).into(); }
        if has(&n, &["color", "colour"]) { return pick(COLORS, i).into(); }
        if has(&n, &["category", "type", "genre", "kind", "tag", "level"]) { return pick(CATEGORIES, i).into(); }
        if has(&n, &["diet"]) { return pick(DIETS, i).into(); }
        if has(&n, &["ingredient"]) { return (0..4).map(|k| pick(INGREDIENTS, i + k * 3)).collect::<Vec<_>>().join(", "); }
        if has(&n, &["allerg"]) { return pick(ALLERGENS, i).into(); }
        if has(&n, &["price", "cost", "amount"]) { return format!("${:.2}", self.number(&n, i)); }
        if has(&n, &["date", "day"]) { return date(-(i as f64)).split('T').next().unwrap_or("").to_string(); }
        if has(&n, &["time", "duration", "prep", "cook"]) { return format!("{} min", self.number("duration", i).round()); }
        if has(&n, &["description", "desc", "bio", "about", "content", "body", "details", "summary", "notes", "text", "caption", "message", "comment", "review", "subtitle", "info", "instruction"]) {
            let lead = titles(domain).get(i % titles(domain).len().max(1)).copied();
            return match (domain, lead) {
                (Domain::Message, Some(m)) => m.to_string(),
                _ => format!("{} {}", pick(SENTENCES, i), pick(SENTENCES, i + 3)),
            };
        }
        if has(&n, &["first"]) { return person_name().split(' ').next().unwrap_or("").into(); }
        if has(&n, &["last", "surname"]) { return person_name().split(' ').nth(1).unwrap_or("").into(); }
        if has(&n, &["user", "author", "owner", "display", "full_name", "fullname", "username", "creator", "driver", "host", "doctor", "student", "teacher", "customer", "client"]) || (domain == Domain::Person && has(&n, &["name"])) || collection_is_users(self, collection) && has(&n, &["name"]) {
            let p = person_name();
            return if has(&n, &["username", "handle"]) { format!("@{}", p.to_lowercase().replace(' ', "")) } else if domain == Domain::Health && has(&n, &["doctor"]) { format!("Dr. {p}") } else { p };
        }
        let pool = titles(domain);
        if !pool.is_empty() {
            return pool[i % pool.len()].to_string();
        }
        if has(&n, &["name", "title", "label", "heading"]) || n.is_empty() {
            return format!("{} {}", singular(collection), i + 1);
        }
        format!("{} {}", title_case(name), i + 1)
    }
}

fn collection_is_users(ctx: &Context, collection: &str) -> bool {
    ctx.users.as_ref().is_some_and(|(u, _)| u == collection)
}

/// A builder's placeholder rather than an example (« Product Name », « Hello World », « Lorem ipsum… », « [title] »).
fn placeholder(s: &str) -> bool {
    let l = s.trim().to_lowercase();
    let generic = ["name", "title", "text", "description", "subtitle", "label", "value", "hello world", "lorem", "placeholder", "username", "user name", "full name", "email", "price", "date", "time", "category", "details"];
    l.starts_with('[') || l.starts_with("lorem") || l.starts_with("hello world") || generic.iter().any(|g| l == *g || l.ends_with(&format!(" {g}")) && l.split_whitespace().count() <= 3)
}

/// The template's own network pictures (the photos of its lists and cards), to make its records look like it.
pub fn template_images(p: &Project) -> Vec<String> {
    let mut found = vec![];
    fn walk(v: &serde_json::Value, found: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => {
                let l = s.to_lowercase();
                let picture = [".jpg", ".jpeg", ".png", ".webp"].iter().any(|x| l.split('?').next().unwrap_or("").ends_with(x)) || ["images.unsplash.com", "images.pexels.com", "picsum.photos", "cloudinary"].iter().any(|h| l.contains(h));
                if (l.starts_with("https://") || l.starts_with("http://")) && picture && !l.contains("firebasestorage") && !l.contains(' ') && s.len() < 600 && !found.contains(s) {
                    found.push(s.clone());
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, found)),
            serde_json::Value::Object(o) => o.values().for_each(|x| walk(x, found)),
            _ => {}
        }
    }
    for page in &p.pages {
        walk(&serde_json::to_value(&page.root).unwrap_or_default(), &mut found);
    }
    for c in &p.components {
        walk(&serde_json::to_value(&c.root).unwrap_or_default(), &mut found);
    }
    found.truncate(40);
    found
}

/// The template's references (`collections/*.yaml`: a field's `subType.collectionIdentifier`), kept in the project's
/// settings for the sample data.
pub fn keep_references(p: &mut Project, files: &BTreeMap<String, String>) {
    let mut refs = BTreeMap::new();
    for (path, text) in files {
        let Some(rest) = path.split("collections/").nth(1).filter(|r| r.ends_with(".yaml") && !r.contains('/')) else { continue };
        let _ = rest;
        let Ok(v) = crate::yaml_edit::to_json(text) else { continue };
        let Some(name) = v.pointer("/identifier/name").and_then(|n| n.as_str()) else { continue };
        let fields: Vec<serde_json::Value> = match v.get("fields") { Some(serde_json::Value::Object(o)) => o.values().cloned().collect(), Some(serde_json::Value::Array(a)) => a.clone(), _ => vec![] };
        for f in fields {
            let field = f.pointer("/identifier/name").and_then(|n| n.as_str());
            let target = f.pointer("/dataType/subType/collectionIdentifier/name").or_else(|| f.pointer("/dataType/listType/subType/collectionIdentifier/name")).and_then(|n| n.as_str());
            if let (Some(field), Some(target)) = (field, target) {
                refs.insert(format!("{name}.{field}"), target.to_string());
            }
        }
    }
    if !refs.is_empty() {
        p.settings.insert(REFS.into(), serde_json::to_string(&refs).unwrap_or_default());
    }
    // The values the author saw in the builder for a document's field: the first records show them.
    fn walk(v: &serde_json::Value, out: &mut BTreeMap<String, Vec<String>>) {
        match v {
            serde_json::Value::Object(o) => {
                let example = o.get("mostRecentInputValue").and_then(|x| x.as_str()).filter(|s| !s.trim().is_empty() && s.len() < 300 && !placeholder(s));
                let field = o.get("variable").and_then(|var| var.get("operations")).and_then(|ops| ops.as_array()).and_then(|ops| ops.last())
                    .and_then(|op| op.pointer("/accessDocumentField/fieldIdentifier/name").or_else(|| op.pointer("/accessPostgresRowField/fieldIdentifier/name"))).and_then(|n| n.as_str());
                if let (Some(example), Some(field)) = (example, field) {
                    let list = out.entry(field.to_string()).or_default();
                    if !list.iter().any(|x| x == example) && list.len() < 8 {
                        list.push(example.to_string());
                    }
                }
                o.values().for_each(|x| walk(x, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut examples = BTreeMap::new();
    for (path, text) in files.iter().filter(|(p, _)| p.contains("/node/")) {
        let _ = path;
        if text.contains("mostRecentInputValue") {
            if let Ok(v) = crate::yaml_edit::to_json(text) {
                walk(&v, &mut examples);
            }
        }
    }
    if !examples.is_empty() {
        p.settings.insert(EXAMPLES.into(), serde_json::to_string(&examples).unwrap_or_default());
    }
}

// ---------------------------------------------------------------- the records

/// The records of every collection: (collection, id, fields), the users' first (the demonstration account's document
/// at `demo_uid`), then the collections in an order where a reference finds the records it points to.
pub fn records(p: &Project, demo_uid: &str, demo_email: &str) -> Vec<(String, String, Vec<(String, Sample)>)> {
    let mut ctx = Context::new(p);
    let users_name = crate::settings::get(p, "auth.users_collection", "users");
    let users = p.collections.iter().find(|c| c.name == users_name).or_else(|| p.collections.iter().find(|c| c.name.eq_ignore_ascii_case("users")));
    let mut out = vec![];
    if let Some(users) = users {
        let ids: Vec<String> = std::iter::once(demo_uid.to_string()).chain((1..6).map(|i| format!("sample-user-{i}"))).collect();
        ctx.users = Some((users.name.clone(), ids.clone()));
        for (i, id) in ids.iter().enumerate() {
            let mut fields: Vec<(String, Sample)> = users.fields.iter().map(|f| (f.name.clone(), ctx.value(&users.name, f, i, 0))).collect();
            let name = if i == 0 { super::DEMO_NAME.to_string() } else { person(i + users.name.len()) };
            let email = if i == 0 { demo_email.to_string() } else { format!("{}@example.com", name.to_lowercase().replace(' ', ".")) };
            for (k, v) in fields.iter_mut() {
                match k.as_str() {
                    "uid" => *v = Sample::Str(id.clone()),
                    "email" => *v = Sample::Str(email.clone()),
                    "display_name" | "name" | "full_name" => *v = Sample::Str(name.clone()),
                    _ => {}
                }
            }
            out.push((users.name.clone(), id.clone(), fields));
        }
    }
    // The collections others point to first.
    let mut order: Vec<&crate::model::DataType> = p.collections.iter().filter(|c| Some(c.name.as_str()) != users.map(|u| u.name.as_str())).collect();
    order.sort_by_key(|c| c.fields.iter().filter(|f| f.ty == VarType::DocumentReference).count());
    for c in &order {
        ctx.ids.insert(c.name.clone(), (0..PER_COLLECTION).map(|i| format!("{}-{}", c.name.to_lowercase().replace(|ch: char| !ch.is_ascii_alphanumeric(), ""), i + 1)).collect());
    }
    for c in order {
        let ids = ctx.ids.get(&c.name).cloned().unwrap_or_default();
        for (i, id) in ids.iter().enumerate() {
            let fields = c.fields.iter().map(|f| (f.name.clone(), ctx.value(&c.name, f, i, 0))).collect();
            out.push((c.name.clone(), id.clone(), fields));
        }
    }
    out
}

/// The rows of every Supabase table (its `id` 1, 2, …), its `created_at` recent.
pub fn rows(p: &Project) -> BTreeMap<String, Vec<serde_json::Map<String, serde_json::Value>>> {
    let ctx = Context::new(p);
    let mut out = BTreeMap::new();
    for t in p.data_types.iter().filter(|t| t.folder == "Supabase") {
        let mut rows = vec![];
        for i in 0..PER_COLLECTION {
            let mut row = serde_json::Map::new();
            for f in &t.fields {
                let v = match f.name.as_str() {
                    "id" if f.ty == VarType::Integer => Sample::Int(i as i64 + 1),
                    "id" => Sample::Str(format!("{}-{}", t.name, i + 1)),
                    "created_at" => Sample::Time(date(-(i as f64) * 1.3 - 0.1)),
                    _ => ctx.value(&t.name, f, i, 0),
                };
                row.insert(f.name.clone(), v.json());
            }
            rows.push(row);
        }
        out.insert(t.name.clone(), rows);
    }
    out
}

/// The accounts the template signs in with by itself (a « demo login » whose email and password are typed in its
/// Login action, or kept in an app state variable or a constant): they exist on the local backend too.
pub fn template_accounts(p: &Project) -> Vec<(String, String)> {
    use crate::bindings::Source;
    let value = |text: &str| -> Option<String> {
        let text = text.trim();
        let Some(b) = crate::bindings::bound(text) else {
            return (!text.is_empty() && !text.contains("{{")).then(|| text.to_string());
        };
        let list = match b.source { Source::AppState => &p.app_state, Source::Constant => &p.constants, _ => return None };
        list.iter().find(|v| v.name == b.name).map(|v| v.default.trim().to_string()).filter(|d| !d.is_empty())
    };
    let mut out: Vec<(String, String)> = vec![];
    for c in crate::action_exports::calls(p).iter().filter(|c| c.kind == "login" && matches!(c.get("provider"), "" | "Email")) {
        if let (Some(email), Some(password)) = (value(c.get("email")), value(c.get("password"))) {
            let email = email.to_lowercase();
            if email.contains('@') && password.len() >= 6 && email != super::DEMO_EMAIL && !out.iter().any(|(e, _)| *e == email) {
                out.push((email, password));
            }
        }
    }
    out
}

// ---------------------------------------------------------------- writing to the emulators

fn auth_url(suite: &Suite, path: &str) -> String {
    format!("http://127.0.0.1:{}/identitytoolkit.googleapis.com/v1/{path}", suite.auth)
}

/// The demonstration account (created once for every local project): its uid.
pub fn demo_account(suite: &Suite) -> Result<String, String> {
    account(suite, super::DEMO_EMAIL, super::DEMO_PASSWORD, super::DEMO_NAME)
}

/// An account of the emulators (created if it isn't there): its uid.
pub fn account(suite: &Suite, email: &str, password: &str, name: &str) -> Result<String, String> {
    let body = serde_json::json!({ "email": email, "password": password, "returnSecureToken": true });
    let (code, text) = super::http("POST", &auth_url(suite, "accounts:signUp?key=fullapp-local"), Some(&body))?;
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    if code == 200 {
        let uid = v["localId"].as_str().unwrap_or_default().to_string();
        let update = serde_json::json!({ "localId": uid, "displayName": name, "emailVerified": true });
        let _ = super::http("POST", &auth_url(suite, &format!("projects/{SUITE_PROJECT}/accounts:update")), Some(&update));
        return Ok(uid);
    }
    let (code, text) = super::http("POST", &auth_url(suite, "accounts:signInWithPassword?key=fullapp-local"), Some(&body))?;
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    match v["localId"].as_str() {
        Some(uid) if code == 200 => Ok(uid.to_string()),
        _ => Err(format!("The account {email} couldn't be created ({code}): {text}")),
    }
}

fn documents_url(suite: &Suite, project: &str) -> Result<String, String> {
    let port = suite.firestore.ok_or("Firestore isn't running (Java is missing).")?;
    Ok(format!("http://127.0.0.1:{port}/v1/projects/{project}/databases/(default)/documents"))
}

fn commit(suite: &Suite, project: &str, writes: Vec<serde_json::Value>) -> Result<(), String> {
    let url = format!("{}:commit", documents_url(suite, project)?);
    for chunk in writes.chunks(200) {
        let (code, text) = super::http("POST", &url, Some(&serde_json::json!({ "writes": chunk })))?;
        if code != 200 {
            return Err(format!("Firestore refused the sample data ({code}): {}", text.chars().take(300).collect::<String>()));
        }
    }
    Ok(())
}

fn doc_name(project: &str, collection: &str, id: &str) -> String {
    format!("projects/{project}/databases/(default)/documents/{collection}/{id}")
}

fn update(project: &str, collection: &str, id: &str, fields: &[(String, Sample)]) -> serde_json::Value {
    let fields: serde_json::Map<String, serde_json::Value> = fields.iter().map(|(k, v)| (k.clone(), v.firestore(project))).collect();
    serde_json::json!({ "update": { "name": doc_name(project, collection, id), "fields": fields } })
}

/// A document of the emulators (its fields in Firestore's form), when it exists.
fn read_doc(suite: &Suite, project: &str, path: &str) -> Option<serde_json::Value> {
    let (code, text) = super::http("GET", &format!("{}/{path}", documents_url(suite, project).ok()?), None).ok()?;
    (code == 200).then(|| serde_json::from_str(&text).ok()).flatten()
}

/// What seeding did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seeded {
    pub records: usize,
    pub collections: usize,
    pub already: bool,
}

/// Fills the project's collections (once: a project already seeded keeps its data, `force` seeds again over it).
pub fn firebase(p: &Project, suite: &Suite, force: bool) -> Result<Seeded, String> {
    let project = super::project_id(p);
    let demo = demo_account(suite)?;
    if p.collections.is_empty() || suite.firestore.is_none() {
        return Ok(Seeded::default());
    }
    if !force {
        if let Some(marker) = read_doc(suite, &project, &format!("{MARKERS}/seed")) {
            if marker.pointer("/fields/version/integerValue").and_then(|v| v.as_str()) == Some(&VERSION.to_string()) {
                return Ok(Seeded { already: true, ..Default::default() });
            }
        }
    }
    let records = records(p, &demo, super::DEMO_EMAIL);
    let mut writes: Vec<serde_json::Value> = records.iter().map(|(c, id, fields)| update(&project, c, id, fields)).collect();
    let n = records.len();
    let marker = vec![("version".to_string(), Sample::Int(VERSION as i64)), ("demo_uid".into(), Sample::Str(demo.clone())), ("seeded_at".into(), Sample::Time(date(0.0)))];
    writes.push(update(&project, MARKERS, "seed", &marker));
    // The template's own sign-in accounts, with a users document like the demonstration account's.
    if let Some((users, _, demo_fields)) = records.iter().find(|r| r.1 == demo) {
        for (email, password) in template_accounts(p) {
            let name = title_case(email.split('@').next().unwrap_or("User"));
            let Ok(uid) = account(suite, &email, &password, &name) else { continue };
            let fields: Vec<(String, Sample)> = demo_fields.iter().map(|(k, v)| (k.clone(), match k.as_str() {
                "uid" => Sample::Str(uid.clone()),
                "email" => Sample::Str(email.clone()),
                "display_name" | "name" | "full_name" => Sample::Str(name.clone()),
                _ => v.clone(),
            })).collect();
            writes.push(update(&project, users, &uid, &fields));
        }
    }
    commit(suite, &project, writes)?;
    Ok(Seeded { records: n, collections: p.collections.len(), already: false })
}

/// Empties the project's Firestore data (Settings › Firebase › Reset sample data), before seeding again.
pub fn reset_firebase(p: &Project, suite: &Suite) -> Result<(), String> {
    let port = suite.firestore.ok_or("Firestore isn't running.")?;
    let url = format!("http://127.0.0.1:{port}/emulator/v1/projects/{}/databases/(default)/documents", super::project_id(p));
    let (code, text) = super::http("DELETE", &url, None)?;
    if code != 200 {
        return Err(format!("The local Firestore data wasn't deleted ({code}): {text}"));
    }
    Ok(())
}

/// The accounts of the suite: (uid, email).
fn accounts(suite: &Suite) -> Vec<(String, String)> {
    let Ok((200, text)) = super::http("POST", &auth_url(suite, &format!("projects/{SUITE_PROJECT}/accounts:query")), Some(&serde_json::json!({ "returnUserInfo": true }))) else { return vec![] };
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    v["userInfo"].as_array().cloned().unwrap_or_default().iter().filter_map(|u| Some((u["localId"].as_str()?.to_string(), u["email"].as_str().unwrap_or("").to_string()))).collect()
}

/// Gives the accounts created in the app their own records: their users document completed (the fields the sign-up
/// didn't write), a copy of the records the demonstration account owns, and their place in the lists of users.
/// Each account once per project.
pub fn adopt_new_accounts(p: &Project, suite: &Suite) -> Result<usize, String> {
    let project = super::project_id(p);
    let Some(seed) = read_doc(suite, &project, &format!("{MARKERS}/seed")) else { return Ok(0) };
    let demo = seed.pointer("/fields/demo_uid/stringValue").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let records = records(p, &demo, super::DEMO_EMAIL);
    let Some(users) = records.first().map(|r| r.0.clone()).filter(|u| records.iter().any(|r| &r.0 == u && r.1 == demo)) else { return Ok(0) };
    let mut adopted = 0;
    for (uid, email) in accounts(suite) {
        if uid == demo || read_doc(suite, &project, &format!("{MARKERS}/adopted-{uid}")).is_some() {
            continue;
        }
        // The app writes the users document at sign-up: wait for it (its email, its name).
        let Some(own) = read_doc(suite, &project, &format!("{users}/{uid}")) else { continue };
        let mut writes = vec![];
        // The fields the sign-up didn't write (or wrote empty): sample values, the name made from the email.
        let present: Vec<String> = own["fields"].as_object().map(|o| o.iter().filter(|(_, v)| v.get("nullValue").is_none() && v.get("stringValue").is_none_or(|s| s.as_str() != Some(""))).map(|(k, _)| k.clone()).collect()).unwrap_or_default();
        if let Some((_, _, fields)) = records.iter().find(|r| r.0 == users && r.1 == demo) {
            let name = title_case(email.split('@').next().unwrap_or("").replace('.', " ").as_str());
            let missing: Vec<(String, Sample)> = fields.iter().filter(|(k, _)| !present.contains(k) && !["email", "uid", "created_time"].contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), if matches!(k.as_str(), "display_name" | "name" | "full_name") && !name.is_empty() { Sample::Str(name.clone()) } else { v.clone() })).collect();
            if !missing.is_empty() {
                let mask: Vec<String> = missing.iter().map(|(k, _)| k.clone()).collect();
                let mut w = update(&project, &users, &uid, &missing);
                w["updateMask"] = serde_json::json!({ "fieldPaths": mask });
                writes.push(w);
            }
        }
        // The demonstration account's records, copied for this account.
        let demo_ref = Sample::Ref(users.clone(), demo.clone());
        for (collection, id, fields) in records.iter().filter(|r| r.0 != users) {
            let owned: Vec<&String> = fields.iter().filter(|(_, v)| *v == demo_ref).map(|(k, _)| k).collect();
            if !owned.is_empty() {
                let copy: Vec<(String, Sample)> = fields.iter().map(|(k, v)| (k.clone(), if *v == demo_ref { Sample::Ref(users.clone(), uid.clone()) } else { v.clone() })).collect();
                writes.push(update(&project, collection, &format!("{id}-{}", &uid[..uid.len().min(8)].to_lowercase()), &copy));
            }
            for (field, value) in fields {
                if let Sample::List(items) = value {
                    if items.contains(&demo_ref) {
                        let r = Sample::Ref(users.clone(), uid.clone()).firestore(&project);
                        writes.push(serde_json::json!({ "transform": { "document": doc_name(&project, collection, id), "fieldTransforms": [{ "fieldPath": field, "appendMissingElements": { "values": [r] } }] } }));
                    }
                }
            }
        }
        writes.push(update(&project, MARKERS, &format!("adopted-{uid}"), &[("email".into(), Sample::Str(email))]));
        commit(suite, &project, writes)?;
        adopted += 1;
    }
    Ok(adopted)
}

/// Watches the accounts created in the app while the local backend is in use (every few seconds), for
/// [`adopt_new_accounts`]. Stops when dropped.
pub struct Adopter {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Adopter {
    pub fn start(p: Project, suite: Suite) -> Self {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = stop.clone();
        let _ = std::thread::Builder::new().name("local-backend-accounts".into()).spawn(move || {
            while !flag.load(std::sync::atomic::Ordering::Relaxed) {
                if let Ok(n) = adopt_new_accounts(&p, &suite) {
                    if n > 0 {
                        println!("Local backend: sample records given to {n} new account(s).");
                    }
                }
                for _ in 0..15 {
                    if flag.load(std::sync::atomic::Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
            }
        });
        Adopter { stop }
    }
}

impl Drop for Adopter {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DataType, Variable};

    fn meal_planner() -> Project {
        let mut p = crate::model::project_from_template("Blank", "Meal Planner");
        let f = |n: &str, t: VarType| Variable::new(n, t, "");
        let list = |n: &str, t: VarType| { let mut v = Variable::new(n, t, ""); v.is_list = true; v };
        p.collections.push(DataType { name: "users".into(), fields: vec![f("email", VarType::String), f("display_name", VarType::String), f("photo_url", VarType::ImagePath), f("uid", VarType::String), f("created_time", VarType::DateTime), f("diet", VarType::String), list("allergens", VarType::String)], folder: String::new() });
        p.collections.push(DataType { name: "meals".into(), fields: vec![f("meal_name", VarType::String), f("meal_image", VarType::ImagePath), f("meal_ingredients", VarType::String), list("meal_allergens", VarType::String), list("meal_favorites", VarType::DocumentReference), f("meal_calories", VarType::Integer), list("meal_diet", VarType::String)], folder: String::new() });
        p.settings.insert(REFS.into(), r#"{"meals.meal_favorites":"users"}"#.into());
        p
    }

    #[test]
    fn records_fit_their_fields() {
        let p = meal_planner();
        let r = records(&p, "demo-uid", "demo@fullapp.dev");
        let users: Vec<_> = r.iter().filter(|x| x.0 == "users").collect();
        let meals: Vec<_> = r.iter().filter(|x| x.0 == "meals").collect();
        assert_eq!((users.len(), meals.len()), (6, PER_COLLECTION));
        let get = |rec: &(String, String, Vec<(String, Sample)>), k: &str| rec.2.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap();
        assert_eq!(users[0].1, "demo-uid");
        assert_eq!(get(users[0], "email"), Sample::Str("demo@fullapp.dev".into()));
        assert_eq!(get(users[0], "uid"), Sample::Str("demo-uid".into()));
        // A dish, a picture, calories, allergens from their list, the demonstration account among the favourites.
        assert_eq!(get(meals[0], "meal_name"), Sample::Str("Grilled Chicken Salad".into()));
        assert!(matches!(get(meals[0], "meal_image"), Sample::Str(s) if s.starts_with("https://")));
        assert!(matches!(get(meals[1], "meal_calories"), Sample::Int(n) if (150..=800).contains(&n)));
        assert!(matches!(get(meals[0], "meal_allergens"), Sample::List(v) if v.iter().all(|x| matches!(x, Sample::Str(s) if ALLERGENS.contains(&s.as_str())))));
        assert!(matches!(get(meals[0], "meal_favorites"), Sample::List(v) if v.contains(&Sample::Ref("users".into(), "demo-uid".into()))));
        // Firestore's form.
        assert_eq!(get(meals[1], "meal_calories").firestore("demo-x")["integerValue"].as_str().map(|s| s.parse::<i64>().is_ok()), Some(true));
        assert_eq!(Sample::Ref("users".into(), "u1".into()).firestore("demo-x")["referenceValue"], "projects/demo-x/databases/(default)/documents/users/u1");
    }

    #[test]
    fn builder_placeholders_are_not_examples() {
        for p in ["Product Name", "Post Name", "Hello World", "Lorem ipsum dolor", "[title]", "Name", "Facility Name"] {
            assert!(placeholder(p), "{p}");
        }
        for e in ["Chicken & Cheese Quesadilla with Tomato & Avocado Salsa", "Early Childhood", "jasper@nomo.codes"] {
            assert!(!placeholder(e), "{e}");
        }
    }

    #[test]
    fn dates_are_rfc3339() {
        let d = date(0.0);
        assert_eq!(d.len(), 20, "{d}");
        assert!(d.starts_with("20") && d.ends_with('Z') && d.as_bytes()[10] == b'T');
        assert!(date(-1.0) < date(0.0) && date(1.0) > date(0.0));
    }

    #[test]
    fn supabase_rows_have_ids() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        p.data_types.push(DataType { name: "products".into(), fields: vec![Variable::new("id", VarType::Integer, ""), Variable::new("name", VarType::String, ""), Variable::new("price", VarType::Double, "")], folder: "Supabase".into() });
        let rows = rows(&p);
        let products = &rows["products"];
        assert_eq!(products.len(), PER_COLLECTION);
        assert_eq!(products[2]["id"], 3);
        assert_eq!(products[0]["name"], "Wireless Headphones");
        assert!(products[0]["price"].as_f64().is_some_and(|v| v > 0.0));
    }
}
