//! Windows SMTC (System Media Transport Controls) entegrasyonu.
//! windows crate 0.58 ile GlobalSystemMediaTransportControls API kullanır.
//! Spotify, Chrome, Edge, Groove Music, Windows Media Player desteklenir.

use super::types::MediaData;
use tracing::debug;

/// Mevcut SMTC oturumundan medya bilgisini okur.
/// Hata durumunda MediaData::default() döner (sessiz hata).
#[cfg(target_os = "windows")]
pub fn get_media_info() -> MediaData {
    match get_media_inner() {
        Ok(d) => d,
        Err(e) => {
            debug!("SMTC read error (normal if nothing playing): {}", e);
            MediaData::default()
        }
    }
}

#[cfg(target_os = "windows")]
fn get_media_inner() -> Result<MediaData, Box<dyn std::error::Error>> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus;

    // WinRT async → blocking get
    let manager = GlobalSystemMediaTransportControlsSessionManager
        ::RequestAsync()?
        .get()?;

    // Aktif oturum yoksa boş döndür
    let session = match manager.GetCurrentSession() {
        Ok(s) => s,
        Err(_) => return Ok(MediaData::default()),
    };

    // ─── Oynatma durumu ───────────────────────────────────────────────────
    let playback = session.GetPlaybackInfo()?;
    let status   = playback.PlaybackStatus()?;
    let playing  = matches!(
        status,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
    );

    // ─── Timeline ─────────────────────────────────────────────────────────
    let (pos_secs, dur_secs) = match session.GetTimelineProperties() {
        Ok(tl) => {
            let pos = tl.Position().map(|ts| ts.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            let dur = tl.EndTime().map(|ts| ts.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            (pos, dur)
        }
        Err(_) => (0.0, 0.0),
    };

    // ─── Metadata ─────────────────────────────────────────────────────────
    let props  = session.TryGetMediaPropertiesAsync()?.get()?;
    let title  = props.Title().map(|s| s.to_string()).unwrap_or_default();
    let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
    let album  = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();

    let progress = if dur_secs > 0.0 {
        (pos_secs / dur_secs * 100.0) as f32
    } else {
        0.0
    };

    // ─── Thumbnail ────────────────────────────────────────────────────────
    let thumbnail: Option<String> = (|| -> Result<String, Box<dyn std::error::Error>> {
        let stream_ref = props.Thumbnail()?;
        let stream = stream_ref.OpenReadAsync()?.get()?;
        let size = stream.Size()? as usize;
        // Büyük albüm görselleri event payload'ını şişirip RAM/CPU maliyetini artırıyor.
        if size > 256 * 1024 {
            return Err("thumbnail too large".into());
        }
        let mut buffer = vec![0u8; size];

        use windows::Storage::Streams::DataReader;
        let reader = DataReader::CreateDataReader(&stream)?;
        reader.LoadAsync(size as u32)?.get()?;
        reader.ReadBytes(&mut buffer)?;

        use base64::Engine;
        Ok(base64::engine::general_purpose::STANDARD.encode(&buffer))
    })().ok();

    Ok(MediaData {
        title,
        artist,
        album,
        playing,
        progress,
        duration_secs: dur_secs,
        position_secs: pos_secs,
        thumbnail,
    })
}

#[cfg(not(target_os = "windows"))]
pub fn get_media_info() -> MediaData {
    MediaData::default()
}
