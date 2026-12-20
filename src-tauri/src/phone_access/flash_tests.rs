//! ACE Music v1 Flash from the phone: the license gate of the studio and the limits of the profile.
use super::*;
use crate::flash::gates::macos::ready_except_for_license;

struct Phone {
    state: Arc<AppState>,
    base: String,
    http: reqwest::Client,
}

impl Phone {
    async fn pair(state: AppState) -> Self {
        let state = Arc::new(state);
        let status = set(&state, Arc::new(|| {}), Some(true), false, 0).await;
        Self {
            base: format!("https://127.0.0.1:{}", status.unwrap().web_port),
            http: tls_tests::trusted_client(&state),
            state,
        }
    }

    async fn answer(&self, request: reqwest::RequestBuilder) -> (u16, Value) {
        let request = request.bearer_auth(token(&self.state).unwrap());
        let response = request.send().await.unwrap();
        (response.status().as_u16(), response.json().await.unwrap())
    }

    async fn profile(&self) -> Value {
        let request = self
            .http
            .get(format!("{}/api/generation-profile", self.base));
        self.answer(request).await.1
    }

    /// Submit what the mobile form sends.
    async fn generate(&self, duration: f64) -> (u16, Value) {
        let selection = self.profile().await["selection"].clone();
        let form = json!({"model_selection": selection, "title": "", "prompt": "Warm jazz",
            "style": "", "instrumental": true, "lyrics": "", "duration": duration,
            "variants": 1, "folder_id": null, "keep_caption": true, "seed": -1});
        let request = self.http.post(format!("{}/api/generate", self.base));
        self.answer(request.json(&form)).await
    }

    fn songs(&self) -> Vec<Song> {
        self.state.db.songs(&SongFilter::default()).unwrap()
    }
}

#[tokio::test]
async fn songs_wait_for_the_license_decision_on_the_computer() {
    let root = tempfile::tempdir().unwrap();
    let Some(state) = ready_except_for_license(root.path()) else {
        return;
    };
    let phone = Phone::pair(state).await;
    let profile = phone.profile().await;
    assert_eq!(profile["available"], false);
    assert_eq!(profile["unavailable_reason"], consent::REQUIRED);
    let (status, refused) = phone.generate(30.0).await;
    assert_eq!(status, 400);
    assert_eq!(refused["detail"], consent::REMOTE_HINT);
    assert!(phone.songs().is_empty());
    assert!(consent::ensure(crate::flash::PROVIDER, root.path()).is_err());

    consent::accept_for_test(root.path());
    let profile = phone.profile().await;
    assert_eq!(profile["available"], true);
    assert_eq!(profile["unavailable_reason"], Value::Null);
    assert_eq!(phone.generate(601.0).await.0, 400);
    assert_eq!(phone.generate(600.0).await.0, 200);
    let songs = phone.songs();
    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].params["inference_steps"], 16);
    assert!(songs[0].params["flash"].is_null());
    phone.state.phone_access.stop().await;
}
