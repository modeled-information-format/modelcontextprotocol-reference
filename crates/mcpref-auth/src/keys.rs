//! The keys that an issuer signs with.

use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use jsonwebtoken::Algorithm;
use jsonwebtoken::jwk::{Jwk, PublicKeyUse};
use mcpref_core::log::Event;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::{Https, Issuer};

/// How long keys count as new. After that the server asks for them again.
const FRESH: Duration = Duration::from_hours(1);

/// How long the last keys still count while the issuer cannot be reached.
const USABLE: Duration = Duration::from_hours(24);

/// The shortest time between two looks. Otherwise anyone could make this server call the issuer as often as
/// they like, with tokens that name a key that does not exist.
const PAUSE: Duration = Duration::from_secs(10);

/// Why there is no key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoKey {
    /// The issuer has no such key.
    Unknown,
    /// The issuer cannot be reached, so nobody can say.
    Unreachable,
}

#[derive(Debug)]
struct Known {
    keys: Vec<Jwk>,
    since: Instant,
}

/// One issuer, and what it signs with.
#[derive(Debug)]
pub struct Keys {
    pub issuer: Issuer,
    https: Https,
    known: RwLock<Option<Arc<Known>>>,
    /// When the server last looked. Only one request looks at a time, and the others wait for it.
    looked: Mutex<Option<Instant>>,
}

/// The part of the issuer's metadata that matters here.
#[derive(Deserialize)]
struct Metadata {
    issuer: String,
    jwks_uri: String,
}

#[derive(Deserialize)]
struct KeySet {
    keys: Vec<Value>,
}

impl Keys {
    pub fn new(issuer: Issuer, https: Https) -> Self {
        Self {
            issuer,
            https,
            known: RwLock::default(),
            looked: Mutex::default(),
        }
    }

    /// Finds the key that a token names. While the issuer does not answer, only one request at a time waits
    /// for it, and the others go on with the last keys.
    pub async fn find(&self, id: Option<&str>, algorithm: Algorithm) -> Result<Jwk, NoKey> {
        let key = |longest| {
            self.known(longest)
                .and_then(|one| pick(&one.keys, id, algorithm))
        };
        if let Some(key) = key(FRESH) {
            return Ok(key);
        }
        let mut looked = match (key(USABLE), self.looked.try_lock()) {
            (_, Ok(looked)) => looked,
            (Some(old), Err(_)) => return Ok(old),
            (None, Err(_)) => self.looked.lock().await,
        };
        // Another request may have found it while this one waited.
        if let Some(key) = key(FRESH) {
            return Ok(key);
        }
        if looked.is_none_or(|last| last.elapsed() >= PAUSE) {
            self.look().await;
            *looked = Some(Instant::now());
        }
        drop(looked);
        if self.known(USABLE).is_none() {
            return Err(NoKey::Unreachable);
        }
        key(USABLE).ok_or(NoKey::Unknown)
    }

    /// The last keys, unless they are older than this.
    fn known(&self, longest: Duration) -> Option<Arc<Known>> {
        let known = self.known.read().unwrap_or_else(PoisonError::into_inner);
        known
            .clone()
            .filter(|known| known.since.elapsed() < longest)
    }

    /// Asks the issuer for its keys. The last ones stay if that fails.
    async fn look(&self) {
        let (https, issuer) = (self.https.clone(), self.issuer.clone());
        let found = tokio::task::spawn_blocking(move || fetch(&https, &issuer));
        let Ok(Some(keys)) = found.await else {
            Event::new("keys_unavailable").warn();
            return;
        };
        let count = u64::try_from(keys.len()).unwrap_or(u64::MAX);
        Event::new("keys_loaded").count(count).info();
        let since = Instant::now();
        *self.known.write().unwrap_or_else(PoisonError::into_inner) =
            Some(Arc::new(Known { keys, since }));
    }
}

fn fetch(https: &Https, issuer: &Issuer) -> Option<Vec<Jwk>> {
    let mut places = issuer.metadata().into_iter();
    // Metadata that names another issuer is not this one's, whoever sent it.
    let metadata = places.find_map(|place| {
        let found = https.json::<Metadata>(&place);
        found.filter(|found| found.issuer == issuer.as_str())
    })?;
    let set = https.json::<KeySet>(&metadata.jwks_uri)?;
    // One key of a kind that this server does not know must not hide the others.
    let keys = set.keys.into_iter().map(serde_json::from_value);
    Some(keys.filter_map(Result::ok).collect())
}

/// The one key that a token can mean. If a token names none and there are several, there is no answer.
fn pick(keys: &[Jwk], id: Option<&str>, algorithm: Algorithm) -> Option<Jwk> {
    let fits = |key: &&Jwk| {
        let about = &key.common;
        let signs = matches!(about.public_key_use, None | Some(PublicKeyUse::Signature));
        let named = id.is_none_or(|id| about.key_id.as_deref() == Some(id));
        let made_for = about.key_algorithm;
        let suits = made_for.is_none_or(|one| one.to_string() == format!("{algorithm:?}"));
        signs && named && suits
    };
    let mut fitting = keys.iter().filter(fits);
    let key = fitting.next()?;
    fitting.next().is_none().then(|| key.clone())
}
