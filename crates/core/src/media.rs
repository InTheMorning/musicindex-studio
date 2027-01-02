//! Facts of an imported audio file or image file, the WAV to FLAC
//! conversion, and the MP3 encoder (ADR 0026 items 1 to 4,
//! ADR 0032 items 1 to 5, ADR 0033 items 1 to 4, 10 and 11).
//!
//! The core reads tags with `lofty`. It converts a WAV file to FLAC
//! with `hound` and `flacenc`. It encodes a WAV file or a FLAC file to
//! MP3 with `mp3lame-encoder`, and decodes a FLAC file for the encoder
//! with `claxon`. `mp3lame-encoder` compiles LAME from its bundled
//! source at build time. Each other library is pure Rust.

use std::borrow::Cow;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use flacenc::component::BitRepr;
use flacenc::error::Verify;
use lofty::config::WriteOptions;
use lofty::file::FileType;
use lofty::id3::v2::Id3v2Tag;
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::tag::{Tag, TagType};

use crate::text::{self, Message, Value};

/// The kind of a [`MediaError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MediaErrorKind {
    /// The content is not a media type that Studio accepts.
    Unsupported,
    /// A file operation or a tag operation failed.
    Io,
}

/// An error from [`import`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaError {
    kind: MediaErrorKind,
    message: Message,
}

impl MediaError {
    fn new(kind: MediaErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> MediaErrorKind {
        self.kind
    }
}

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for MediaError {}

/// The kind-specific facts of an [`Imported`] file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportedKind {
    /// An audio file, with the facts from its tags.
    Audio {
        /// The title tag, or the title that the file name gives.
        title: Option<String>,
        /// The track number tag.
        track_number: Option<u32>,
        /// The duration, as `HH:MM:SS`.
        duration: Option<String>,
    },
    /// An image file.
    Image,
    /// A lyrics file. Studio reads no tags from it.
    Lyrics,
}

/// The facts of a file that the user selected for import (ADR 0026,
/// ADR 0032, ADR 0033).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// The name to keep for the file. A WAV file or a FLAC file gets
    /// the extension `.mp3`, because the MP3 file is the enclosure of
    /// the track (ADR 0033 items 1 and 5).
    pub file_name: String,
    /// The file to keep: the source file, or a new MP3 file in the
    /// same folder.
    pub path: PathBuf,
    /// The media type, such as `audio/mpeg` or `image/png`.
    pub media_type: String,
    /// The size of `path` in bytes.
    pub size: u64,
    /// The kind-specific facts.
    pub kind: ImportedKind,
    /// True when Studio converted a WAV file to FLAC.
    pub converted_from_wav: bool,
    /// The lossless file of a WAV file or a FLAC file: the converted
    /// FLAC file, or the source FLAC file. `None` for each other file
    /// (ADR 0033 item 1).
    pub lossless: Option<ImportedFile>,
}

/// The facts of a file that goes with the main file of an [`Imported`]
/// result (ADR 0033 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedFile {
    /// The name to keep for the file.
    pub file_name: String,
    /// The file to keep.
    pub path: PathBuf,
    /// The media type, such as `audio/flac`.
    pub media_type: String,
    /// The size of `path` in bytes.
    pub size: u64,
}

/// Read the facts of an audio file, an image file or a lyrics file. Give a
/// WAV file or a FLAC file an MP3 enclosure, with its tags (ADR 0026 items
/// 1 to 4, ADR 0032 items 1 to 5, ADR 0033 items 1 to 4, 10 and 11).
///
/// `name` is the file name that the user selected.
///
/// # Errors
///
/// Gives [`MediaErrorKind::Unsupported`] when the content is not one of
/// the accepted media types, or when a lyrics file is not valid UTF-8.
/// Gives it also when a WAV file or a FLAC file does not have 16-bit or
/// 24-bit integer samples, or when it has more than two channels. Gives [`MediaErrorKind::Io`] when a file operation or a
/// tag operation fails.
pub fn import(source: &Path, name: &str) -> Result<Imported, MediaError> {
    import_with_output(source, name, source)
}

/// Read import facts and write converted files at the supplied path
///
/// The output path supplies the stem for the MP3 and FLAC files.
///
/// # Errors
/// Gives the same media errors as [`import`].
pub fn import_with_output(
    source: &Path,
    name: &str,
    output: &Path,
) -> Result<Imported, MediaError> {
    read_import(source, name, Some(output))
}

/// Read upload facts without conversion
///
/// # Errors
/// Gives a media error when the file cannot be read or its type is unsupported.
pub fn inspect(source: &Path, name: &str) -> Result<Imported, MediaError> {
    read_import(source, name, None)
}

fn read_import(source: &Path, name: &str, output: Option<&Path>) -> Result<Imported, MediaError> {
    if let Some(media_type) = sniff_image(source, name)? {
        let size = file_size(source, name)?;
        return Ok(Imported {
            file_name: name.to_owned(),
            path: source.to_owned(),
            media_type: media_type.to_owned(),
            size,
            kind: ImportedKind::Image,
            converted_from_wav: false,
            lossless: None,
        });
    }

    let probe = Probe::open(source)
        .map_err(|e| io_error(name, e))?
        .guess_file_type()
        .map_err(|e| io_error(name, e))?;
    let Some(file_type) = probe.file_type() else {
        // An audio file or an image file has its result before this
        // point. A file with a lyrics extension is a lyrics file when its
        // content is valid UTF-8 (ADR 0318 item 24).
        if kind_of_path(name) == Some(FileKind::Lyrics) {
            return import_lyrics(source, name);
        }
        return Err(unsupported(name));
    };

    if let Some(output) = output {
        match file_type {
            FileType::Wav => return convert_wav(source, name, output),
            FileType::Flac => return convert_flac(source, name, output),
            _ => {}
        }
    }

    let Some(media_type) = (if file_type == FileType::Wav {
        Some("audio/wav")
    } else {
        audio_media_type(file_type)
    }) else {
        return Err(unsupported(name));
    };

    let tagged_file = probe.read().map_err(|e| io_error(name, e))?;
    let size = file_size(source, name)?;
    let tag = tagged_file.first_tag();
    let title = title_or_file_name(tag, name);
    let track_number = track_number_or_file_name(tag, name);
    let duration = format_duration(tagged_file.properties().duration());

    Ok(Imported {
        file_name: name.to_owned(),
        path: source.to_owned(),
        media_type: media_type.to_owned(),
        size,
        kind: ImportedKind::Audio {
            title: Some(title),
            track_number,
            duration: Some(duration),
        },
        converted_from_wav: false,
        lossless: None,
    })
}

/// Read the facts of a lyrics file. The content must be valid UTF-8.
fn import_lyrics(source: &Path, name: &str) -> Result<Imported, MediaError> {
    let bytes = fs::read(source).map_err(|e| io_error(name, e))?;
    if std::str::from_utf8(&bytes).is_err() {
        return Err(unsupported(name));
    }
    let media_type = crate::remote::media_type_of_name(name).ok_or_else(|| unsupported(name))?;
    Ok(Imported {
        file_name: name.to_owned(),
        path: source.to_owned(),
        media_type,
        size: bytes.len() as u64,
        kind: ImportedKind::Lyrics,
        converted_from_wav: false,
        lossless: None,
    })
}

/// Convert a WAV file to FLAC and to MP3, and copy its title, artist,
/// album and track number tags into the new files. The MP3 file is the
/// main result. The FLAC file is `lossless` (ADR 0032 item 2,
/// ADR 0033 items 1 to 4, 10 and 11).
fn convert_wav(source: &Path, name: &str, output: &Path) -> Result<Imported, MediaError> {
    let source_tagged_file = Probe::open(source)
        .map_err(|e| io_error(name, e))?
        .guess_file_type()
        .map_err(|e| io_error(name, e))?
        .read()
        .map_err(|e| io_error(name, e))?;
    let source_tag = source_tagged_file.first_tag();

    let mut reader = hound::WavReader::open(source).map_err(|e| io_error(name, e))?;
    let spec = reader.spec();
    if spec.sample_format != hound::SampleFormat::Int {
        return Err(MediaError::new(
            MediaErrorKind::Unsupported,
            text::message("error-audio-float", &[("name", Value::Text(name))]),
        ));
    }
    if spec.bits_per_sample != 16 && spec.bits_per_sample != 24 {
        return Err(MediaError::new(
            MediaErrorKind::Unsupported,
            text::message(
                "error-audio-bits-convert",
                &[
                    ("name", Value::Text(name)),
                    ("bits", Value::Text(&spec.bits_per_sample.to_string())),
                ],
            ),
        ));
    }

    let frame_count = reader.duration();
    let samples: Vec<i32> = reader
        .samples::<i32>()
        .collect::<Result<_, hound::Error>>()
        .map_err(|e| io_error(name, e))?;

    let flac_path = output.with_extension("flac");
    encode_flac(&samples, &spec, &flac_path, name)?;

    let title = title_or_file_name(source_tag, name);
    let artist = source_tag
        .and_then(Tag::artist)
        .map(std::borrow::Cow::into_owned);
    let album = source_tag
        .and_then(Tag::album)
        .map(std::borrow::Cow::into_owned);
    let track_number = track_number_or_file_name(source_tag, name);

    let mut flac_tag = Tag::new(TagType::VorbisComments);
    flac_tag.set_title(title.clone());
    if let Some(artist) = artist.clone() {
        flac_tag.set_artist(artist);
    }
    if let Some(album) = album.clone() {
        flac_tag.set_album(album);
    }
    if let Some(track_number) = track_number {
        flac_tag.set_track(track_number);
    }
    flac_tag
        .save_to_path(&flac_path, WriteOptions::default())
        .map_err(|e| io_error(name, e))?;
    let flac_size = file_size(&flac_path, name)?;

    let duration = if spec.sample_rate == 0 {
        Duration::ZERO
    } else {
        Duration::from_secs_f64(f64::from(frame_count) / f64::from(spec.sample_rate))
    };

    let mp3_path = output.with_extension("mp3");
    encode_mp3(
        &samples,
        u32::from(spec.channels),
        spec.bits_per_sample,
        spec.sample_rate,
        &mp3_path,
        name,
    )?;
    write_mp3_tag(&mp3_path, &title, artist, album, track_number, name)?;
    let mp3_size = file_size(&mp3_path, name)?;

    Ok(Imported {
        file_name: file_name_with_extension(name, "mp3"),
        path: mp3_path,
        media_type: "audio/mpeg".to_owned(),
        size: mp3_size,
        kind: ImportedKind::Audio {
            title: Some(title),
            track_number,
            duration: Some(format_duration(duration)),
        },
        converted_from_wav: true,
        lossless: Some(ImportedFile {
            file_name: file_name_with_extension(name, "flac"),
            path: flac_path,
            media_type: "audio/flac".to_owned(),
            size: flac_size,
        }),
    })
}

/// Give a FLAC file an MP3 enclosure, with its tags. The FLAC file
/// stays as it is, as `lossless` (ADR 0033 items 1 to 4, 10 and 11).
fn convert_flac(source: &Path, name: &str, output: &Path) -> Result<Imported, MediaError> {
    let tagged_file = Probe::open(source)
        .map_err(|e| io_error(name, e))?
        .guess_file_type()
        .map_err(|e| io_error(name, e))?
        .read()
        .map_err(|e| io_error(name, e))?;
    let tag = tagged_file.first_tag();
    let title = title_or_file_name(tag, name);
    let artist = tag.and_then(Tag::artist).map(std::borrow::Cow::into_owned);
    let album = tag.and_then(Tag::album).map(std::borrow::Cow::into_owned);
    let track_number = track_number_or_file_name(tag, name);
    let duration = format_duration(tagged_file.properties().duration());

    let mp3_path = output.with_extension("mp3");
    encode_mp3_from_flac(source, &mp3_path, name)?;
    write_mp3_tag(&mp3_path, &title, artist, album, track_number, name)?;
    let mp3_size = file_size(&mp3_path, name)?;
    let flac_size = file_size(source, name)?;

    Ok(Imported {
        file_name: file_name_with_extension(name, "mp3"),
        path: mp3_path,
        media_type: "audio/mpeg".to_owned(),
        size: mp3_size,
        kind: ImportedKind::Audio {
            title: Some(title),
            track_number,
            duration: Some(duration),
        },
        converted_from_wav: false,
        lossless: Some(ImportedFile {
            file_name: name.to_owned(),
            path: source.to_owned(),
            media_type: "audio/flac".to_owned(),
            size: flac_size,
        }),
    })
}

/// Encode `samples` to FLAC with `spec`, and write the result to `path`.
fn encode_flac(
    samples: &[i32],
    spec: &hound::WavSpec,
    path: &Path,
    name: &str,
) -> Result<(), MediaError> {
    let channels = usize::from(spec.channels);
    let bits_per_sample = usize::from(spec.bits_per_sample);
    let sample_rate = usize::try_from(spec.sample_rate).unwrap_or(usize::MAX);

    let config = flacenc::config::Encoder::default()
        .into_verified()
        .map_err(|(_, e)| io_error(name, e))?;
    let source =
        flacenc::source::MemSource::from_samples(samples, channels, bits_per_sample, sample_rate);
    let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
        .map_err(|e| io_error(name, e))?;

    let mut sink = flacenc::bitsink::ByteSink::new();
    stream.write(&mut sink).map_err(|e| io_error(name, e))?;
    fs::write(path, sink.as_slice()).map_err(|e| io_error(name, e))
}

/// Decode the FLAC file at `source` with `claxon`, and encode its
/// samples to MP3 at `mp3_path` (ADR 0033 items 10 and 11).
fn encode_mp3_from_flac(source: &Path, mp3_path: &Path, name: &str) -> Result<(), MediaError> {
    let mut reader = claxon::FlacReader::open(source).map_err(|e| io_error(name, e))?;
    let info = reader.streaminfo();

    let bits_per_sample = u16::try_from(info.bits_per_sample).unwrap_or(u16::MAX);
    if bits_per_sample != 16 && bits_per_sample != 24 {
        return Err(MediaError::new(
            MediaErrorKind::Unsupported,
            text::message(
                "error-audio-bits-encode",
                &[
                    ("name", Value::Text(name)),
                    ("bits", Value::Text(&bits_per_sample.to_string())),
                ],
            ),
        ));
    }

    let samples: Vec<i32> = reader
        .samples()
        .collect::<Result<_, claxon::Error>>()
        .map_err(|e| io_error(name, e))?;

    encode_mp3(
        &samples,
        info.channels,
        bits_per_sample,
        info.sample_rate,
        mp3_path,
        name,
    )
}

/// Encode `samples` to MP3 with LAME, at VBR quality V0, and write the
/// file to `path`. `samples` holds one integer sample of
/// `bits_per_sample` bits per channel per frame, channel interleaved
/// (ADR 0033 items 2 and 10).
fn encode_mp3(
    samples: &[i32],
    channels: u32,
    bits_per_sample: u16,
    sample_rate: u32,
    path: &Path,
    name: &str,
) -> Result<(), MediaError> {
    check_channel_count(channels, name)?;
    // `check_channel_count` already refused a channel count above 2.
    let channel_count = u8::try_from(channels).unwrap_or(2);

    let mut builder = mp3lame_encoder::Builder::new()
        .ok_or_else(|| io_error(name, "cannot create the LAME encoder"))?;
    builder
        .set_num_channels(channel_count)
        .map_err(|e| io_error(name, e))?;
    builder
        .set_sample_rate(sample_rate)
        .map_err(|e| io_error(name, e))?;
    builder
        .set_vbr_mode(mp3lame_encoder::VbrMode::Mtrh)
        .map_err(|e| io_error(name, e))?;
    builder
        .set_vbr_quality(mp3lame_encoder::Quality::Best)
        .map_err(|e| io_error(name, e))?;
    let mut encoder = builder.build().map_err(|e| io_error(name, e))?;

    // LAME takes each integer sample at the full 32-bit range. `samples`
    // holds each sample in its low `bits_per_sample` bits, so the loop
    // shifts it to the top of the 32-bit range.
    let shift = 32 - u32::from(bits_per_sample);
    let mut mp3 = Vec::new();
    // Encode a part of the samples at a time, so that a long file needs
    // no second copy of all its samples in memory.
    let mut left = Vec::with_capacity(ENCODE_FRAMES);
    let mut right = Vec::with_capacity(ENCODE_FRAMES);
    let chunk = ENCODE_FRAMES * usize::from(channel_count);
    for part in samples.chunks(chunk) {
        left.clear();
        right.clear();
        if channel_count == 2 {
            for frame in part.as_chunks::<2>().0 {
                left.push(frame[0] << shift);
                right.push(frame[1] << shift);
            }
        } else {
            left.extend(part.iter().map(|&sample| sample << shift));
        }
        mp3.reserve(mp3lame_encoder::max_required_buffer_size(left.len()));
        let written = if channel_count == 2 {
            encoder.encode_to_vec(
                mp3lame_encoder::DualPcm {
                    left: &left,
                    right: &right,
                },
                &mut mp3,
            )
        } else {
            encoder.encode_to_vec(mp3lame_encoder::MonoPcm(&left), &mut mp3)
        };
        written.map_err(|e| io_error(name, e))?;
    }

    // The final flush needs its own buffer, at least 7200 bytes.
    mp3.reserve(7200);
    encoder
        .flush_to_vec::<mp3lame_encoder::FlushNoGap>(&mut mp3)
        .map_err(|e| io_error(name, e))?;

    // LAME reserves the first frame of `mp3` for the VBR header, but
    // leaves it empty until the whole file is encoded. A reader needs
    // this header for the correct duration of a VBR file. The header
    // goes after any ID3v2 tag that LAME wrote; `studio-core` writes no
    // such tag, so `id3v2_tag_size` is 0, and the header is the first
    // frame of `mp3`.
    let id3v2_size = encoder.id3v2_tag_size();
    let lame_tag_size = encoder.lame_tag_size();
    if lame_tag_size > 0 {
        // The buffer needs its full size before the encoder writes to
        // it: an empty buffer gives no space, so the encoder would
        // refuse it.
        let mut vbr_header = Vec::with_capacity(lame_tag_size);
        encoder.lame_tag_encode_to_vec(&mut vbr_header);
        mp3[id3v2_size..id3v2_size + lame_tag_size].copy_from_slice(&vbr_header);
    }

    fs::write(path, &mp3).map_err(|e| io_error(name, e))
}

/// The number of sample frames that the MP3 encoder takes at a time.
const ENCODE_FRAMES: usize = 1 << 16;

/// Gives `Unsupported`, with `channels` in the message, when `channels`
/// is more than two. LAME encodes mono and stereo sound only
/// (ADR 0033 item 10).
fn check_channel_count(channels: u32, name: &str) -> Result<(), MediaError> {
    if channels > 2 {
        return Err(MediaError::new(
            MediaErrorKind::Unsupported,
            text::message(
                "error-audio-channels",
                &[
                    ("name", Value::Text(name)),
                    ("channels", Value::Text(&channels.to_string())),
                ],
            ),
        ));
    }
    Ok(())
}

/// Write an `ID3v2` tag to the MP3 file at `path`, with the title, the
/// artist, the album and the track number of the source (ADR 0033
/// item 2).
fn write_mp3_tag(
    path: &Path,
    title: &str,
    artist: Option<String>,
    album: Option<String>,
    track_number: Option<u32>,
    name: &str,
) -> Result<(), MediaError> {
    // An `Id3v2Tag` keeps its frames in the sequence of the calls below.
    // A general `Tag` gives the frames in a random sequence when it
    // converts to ID3v2, so two imports of the same file then give
    // different bytes (ADR 0034).
    let mut tag = Id3v2Tag::new();
    tag.set_title(title.to_owned());
    if let Some(artist) = artist {
        tag.set_artist(artist);
    }
    if let Some(album) = album {
        tag.set_album(album);
    }
    if let Some(track_number) = track_number {
        tag.set_track(track_number);
    }
    tag.save_to_path(path, WriteOptions::default())
        .map_err(|e| io_error(name, e))
}

/// The media type of an image, from the first bytes of `source`. Gives
/// `None` when the content does not match an accepted signature.
fn sniff_image(source: &Path, name: &str) -> Result<Option<&'static str>, MediaError> {
    let mut file = fs::File::open(source).map_err(|e| io_error(name, e))?;
    let mut head = [0u8; 12];
    let read = file.read(&mut head).map_err(|e| io_error(name, e))?;
    let head = &head[..read];

    if head.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Ok(Some("image/png"));
    }
    if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(Some("image/jpeg"));
    }
    if head.len() >= 12 && &head[0..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        return Ok(Some("image/webp"));
    }
    // Published music feeds use GIF art (ADR 0032 item 1).
    if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        return Ok(Some("image/gif"));
    }
    Ok(None)
}

/// The media type that Studio accepts for an audio [`FileType`]. Gives
/// `None` for a type that Studio does not accept.
fn audio_media_type(file_type: FileType) -> Option<&'static str> {
    match file_type {
        FileType::Mpeg => Some("audio/mpeg"),
        FileType::Mp4 => Some("audio/mp4"),
        FileType::Flac => Some("audio/flac"),
        FileType::Vorbis | FileType::Opus => Some("audio/ogg"),
        _ => None,
    }
}

/// The title tag, or, with no title tag, the title from `name`.
fn title_or_file_name(tag: Option<&Tag>, name: &str) -> String {
    tag.and_then(Tag::title)
        .map(std::borrow::Cow::into_owned)
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| title_from_file_name(name))
}

/// The title from a file name, with no extension and no leading track
/// number and separator, such as `01 - `.
fn title_from_file_name(name: &str) -> String {
    let stem = Path::new(name).file_stem().map_or_else(
        || name.to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    strip_leading_track_number(&stem).to_owned()
}

/// `text` with no leading track number and separator, such as `01 - `.
/// Gives `text` with no change when it has no such prefix.
fn strip_leading_track_number(text: &str) -> &str {
    leading_track_number(text).map_or(text, |(_, rest)| rest)
}

/// The leading track number of `text` and the text after its separator,
/// such as `01 - `. Gives `None` when `text` has no number with a separator.
/// The number is `None` when it is 0 or too large.
fn leading_track_number(text: &str) -> Option<(Option<u32>, &str)> {
    let digits_end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    if digits_end == 0 {
        return None;
    }
    let after_digits = text[digits_end..].trim_start();
    let rest = after_digits
        .strip_prefix('-')
        .or_else(|| after_digits.strip_prefix('.'))
        .or_else(|| after_digits.strip_prefix('_'))?;
    let number = text[..digits_end].parse::<u32>().ok().filter(|n| *n > 0);
    Some((number, rest.trim_start()))
}

/// The track tag, or, with no track tag, the leading track number of the
/// file name, such as `01` of `01-song.wav` (finding 53 of
/// `docs/reviews/2026-11-23-ui-findings.md`).
fn track_number_or_file_name(tag: Option<&Tag>, name: &str) -> Option<u32> {
    tag.and_then(Tag::track).or_else(|| {
        let stem = Path::new(name).file_stem()?.to_string_lossy();
        leading_track_number(&stem).and_then(|(number, _)| number)
    })
}

/// `name` with its extension replaced by `extension`.
fn file_name_with_extension(name: &str, extension: &str) -> String {
    Path::new(name)
        .with_extension(extension)
        .to_string_lossy()
        .into_owned()
}

/// The duration as `HH:MM:SS`.
fn format_duration(duration: Duration) -> String {
    crate::duration::format_duration(duration.as_secs())
}

/// The size of the file at `path`, in bytes.
fn file_size(path: &Path, name: &str) -> Result<u64, MediaError> {
    fs::metadata(path)
        .map(|metadata| metadata.len())
        .map_err(|e| io_error(name, e))
}

/// A [`MediaErrorKind::Unsupported`] error that names `name`.
fn unsupported(name: &str) -> MediaError {
    MediaError::new(
        MediaErrorKind::Unsupported,
        text::message("error-media-type", &[("name", Value::Text(name))]),
    )
}

/// A [`MediaErrorKind::Io`] error that names `name` and `error`.
fn io_error(name: &str, error: impl fmt::Display) -> MediaError {
    MediaError::new(MediaErrorKind::Io, format!("{name}: {error}"))
}

/// The kind of a file that a file field accepts (ADR 0062 item 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// An image of the formats of ADR 0032 item 1.
    Image,
    /// An audio file of the formats of ADR 0032 item 1.
    Audio,
    /// A lyrics file: `.srt`, `.vtt`, `.txt`, `.json` or `.html`
    /// (ADR 0318 item 24).
    Lyrics,
}

impl FileKind {
    /// Read the name that the API uses: `image`, `audio` or `lyrics`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "image" => Some(Self::Image),
            "audio" => Some(Self::Audio),
            "lyrics" => Some(Self::Lyrics),
            _ => None,
        }
    }
}

/// The kind of the file at `path`, from its extension. The comparison
/// ignores case. The result is `None` for any other extension (ADR 0032
/// item 1, ADR 0062 item 3, ADR 0318 item 24).
#[must_use]
pub fn kind_of_path(path: &str) -> Option<FileKind> {
    let (_, extension) = path.rsplit_once('.')?;
    match extension.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "gif" => Some(FileKind::Image),
        "mp3" | "m4a" | "flac" | "ogg" | "opus" => Some(FileKind::Audio),
        "srt" | "vtt" | "txt" | "json" | "html" => Some(FileKind::Lyrics),
        _ => None,
    }
}

/// The start of an address with the OP3 prefix (ADR 0076).
const OP3_PREFIX: &str = "https://op3.dev/e";

/// The length of the OP3 prefix in `url`, with its `pg=` part and its
/// closing `/`. Gives `None` when `url` has no OP3 prefix.
fn op3_prefix_len(url: &str) -> Option<usize> {
    let rest = url.strip_prefix(OP3_PREFIX)?;
    let after = if rest.starts_with(',') {
        rest.find('/')?
    } else if rest.starts_with('/') {
        0
    } else {
        return None;
    };
    Some(OP3_PREFIX.len() + after + 1)
}

/// The address of a file with no OP3 prefix (ADR 0076 item 1).
///
/// An address with no prefix stays as it is. Else the function removes
/// `https://op3.dev/e`, an optional `,pg=...` part and the `/` after it.
/// When the remaining text has no scheme, the function adds `https://`.
#[must_use]
pub fn plain_address(url: &str) -> Cow<'_, str> {
    let Some(length) = op3_prefix_len(url) else {
        return Cow::Borrowed(url);
    };
    let rest = &url[length..];
    // A placeholder of a file that is not on a file host yet keeps its form
    // (ADR 0122 item 15, ADR 0293 item 36).
    if rest.starts_with("http://")
        || rest.starts_with("https://")
        || rest.starts_with(crate::inventory::PLACEHOLDER_ADDRESS_PREFIX)
    {
        Cow::Borrowed(rest)
    } else {
        Cow::Owned(format!("https://{rest}"))
    }
}

/// Whether `url` has the OP3 prefix (ADR 0076).
#[must_use]
pub fn has_op3_prefix(url: &str) -> bool {
    op3_prefix_len(url).is_some()
}

/// `url` with the OP3 prefix of the feed with the `podcast:guid` `guid`
/// (ADR 0076 items 8 and 9).
///
/// An address with a prefix stays as it is. An `https` address has no scheme
/// after the prefix. An `http` address keeps its scheme. An empty `guid`
/// gives the prefix with no `pg=` part.
#[must_use]
pub fn op3_prefix(url: &str, guid: &str) -> String {
    if has_op3_prefix(url) {
        return url.to_owned();
    }
    let tail = url.strip_prefix("https://").unwrap_or(url);
    if guid.is_empty() {
        format!("{OP3_PREFIX}/{tail}")
    } else {
        format!("{OP3_PREFIX},pg={guid}/{tail}")
    }
}

/// `url` with its plain part replaced by `new_plain`. An OP3 prefix with
/// its `pg=` part stays (ADR 0076 item 4). An address with no prefix gives
/// `new_plain`.
///
/// An `http` address keeps its scheme after the prefix. An `https` address
/// has no scheme after the prefix, as in the form of the OP3 setup page.
#[must_use]
pub fn with_plain_address(url: &str, new_plain: &str) -> String {
    match op3_prefix_len(url) {
        Some(length) => {
            let tail = new_plain.strip_prefix("https://").unwrap_or(new_plain);
            format!("{}{tail}", &url[..length])
        }
        None => new_plain.to_owned(),
    }
}

/// The title of a track in lower case, with each run of other characters than
/// letters and digits replaced by one `-` (ADR 0292 item 4).
pub fn slug_track_title(title: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;
    for character in title.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(character);
            separator = false;
        } else {
            separator = true;
        }
    }
    if slug.is_empty() {
        "track".to_owned()
    } else {
        slug
    }
}

/// The name of a brought file: the stem and the extension of the source
/// address, or an extension from the media type (ADR 0292 items 4 to 6).
pub fn copy_asset_name(url: &str, media_type: &str, stem: &str) -> String {
    let address_path = url.split(['?', '#']).next().unwrap_or_default();
    let extension = address_path
        .rsplit('/')
        .next()
        .and_then(|file| file.rsplit_once('.').map(|(_, extension)| extension))
        .filter(|extension| {
            !extension.is_empty() && extension.chars().all(|c| c.is_ascii_alphanumeric())
        })
        .map_or_else(
            || {
                match media_type.split(';').next().unwrap_or_default().trim() {
                    "audio/mpeg" => "mp3",
                    "audio/mp4" => "m4a",
                    "audio/flac" => "flac",
                    "audio/ogg" => "ogg",
                    "image/jpeg" => "jpg",
                    "image/png" => "png",
                    "image/webp" => "webp",
                    "image/gif" => "gif",
                    _ => "bin",
                }
                .to_owned()
            },
            str::to_ascii_lowercase,
        );
    format!("{stem}.{extension}")
}

/// Add `-2`, `-3` and so on to a name that is already in use (ADR 0292 item 7).
pub fn unique_copy_asset_name<S: std::hash::BuildHasher>(
    name: String,
    seen: &mut std::collections::HashSet<String, S>,
) -> String {
    if seen.insert(name.clone()) {
        return name;
    }
    let (stem, extension) = name.rsplit_once('.').unwrap_or((&name, ""));
    let mut number = 2;
    loop {
        let candidate = if extension.is_empty() {
            format!("{stem}-{number}")
        } else {
            format!("{stem}-{number}.{extension}")
        };
        if seen.insert(candidate.clone()) {
            return candidate;
        }
        number += 1;
    }
}

/// The part of a release that uses an imported file
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ImportPlace {
    /// The audio file of a track.
    Track {
        /// The track position, with the first track at 1.
        position: usize,
        /// The track title at import time.
        title: String,
        /// The name that the person typed, without the extension.
        #[serde(default)]
        name: Option<String>,
    },
    /// The image of a track.
    TrackImage {
        /// The track position, with the first track at 1.
        position: usize,
        /// The track title at import time.
        title: String,
        /// The name that the person typed, without the extension.
        #[serde(default)]
        name: Option<String>,
    },
    /// The lyrics file of a track.
    Transcript {
        /// The track position, with the first track at 1.
        position: usize,
        /// The track title at import time.
        title: String,
        /// The name that the person typed, without the extension.
        #[serde(default)]
        name: Option<String>,
    },
    /// The channel image.
    Cover {
        /// The name that the person typed, without the extension.
        #[serde(default)]
        name: Option<String>,
    },
    /// An image of a different part of the release.
    Image {
        /// The name that the person typed, without the extension.
        #[serde(default)]
        name: Option<String>,
    },
}

impl ImportPlace {
    // The core gives each imported file a safe name before the collision check.
    pub(crate) fn file_name(
        &self,
        file_name: &str,
        media_type: &str,
        names: &std::collections::HashSet<String>,
        episode: bool,
    ) -> String {
        let stem = match self {
            ImportPlace::Track {
                position, title, ..
            }
            | ImportPlace::TrackImage {
                position, title, ..
            }
            | ImportPlace::Transcript {
                position, title, ..
            } => {
                let title = if title.trim().is_empty() {
                    Path::new(file_name)
                        .file_stem()
                        .and_then(|name| name.to_str())
                        .unwrap_or("track")
                } else {
                    title
                };
                let title = slug_track_title(title);
                if episode {
                    title
                } else {
                    format!("{position:02}-{title}")
                }
            }
            ImportPlace::Cover { .. } => "cover".to_owned(),
            ImportPlace::Image { .. } => {
                let mut number = 1;
                while names.iter().any(|name| {
                    Path::new(name).file_stem().and_then(|stem| stem.to_str())
                        == Some(format!("image-{number}").as_str())
                }) {
                    number += 1;
                }
                format!("image-{number}")
            }
        };
        let name = match self {
            ImportPlace::Track { name, .. }
            | ImportPlace::TrackImage { name, .. }
            | ImportPlace::Transcript { name, .. }
            | ImportPlace::Cover { name }
            | ImportPlace::Image { name } => name,
        };
        let stem = name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .map_or(stem, slug_track_title);
        // The import converts a WAV or FLAC file to MP3.
        if matches!(media_type, "audio/wav" | "audio/flac") {
            let source_name = Path::new(file_name).with_extension("mp3");
            return copy_asset_name(&source_name.to_string_lossy(), "audio/mpeg", &stem);
        }
        copy_asset_name(file_name, media_type, &stem)
    }
}

#[cfg(test)]
mod plain_address_tests {
    use super::{op3_prefix, plain_address, with_plain_address};

    #[test]
    fn op3_prefix_handles_https_http_and_prefixed_addresses() {
        assert_eq!(
            op3_prefix("https://a.example/a.mp3", "g-1"),
            "https://op3.dev/e,pg=g-1/a.example/a.mp3"
        );
        assert_eq!(
            op3_prefix("http://a.example/a.mp3", "g-1"),
            "https://op3.dev/e,pg=g-1/http://a.example/a.mp3"
        );
        for done in [
            "https://op3.dev/e,pg=other/a.example/a.mp3",
            "https://op3.dev/e/a.example/a.mp3",
        ] {
            assert_eq!(op3_prefix(done, "g-1"), done);
        }
        assert_eq!(
            op3_prefix("https://a.example/a.mp3", ""),
            "https://op3.dev/e/a.example/a.mp3"
        );
        assert_eq!(
            plain_address(&op3_prefix("http://a.example/a.mp3", "g-1")),
            "http://a.example/a.mp3"
        );
    }

    #[test]
    fn plain_address_removes_each_op3_form() {
        for (given, plain) in [
            (
                "https://op3.dev/e/ipfspodcasting.net/e/music.example.com/a.mp3",
                "https://ipfspodcasting.net/e/music.example.com/a.mp3",
            ),
            (
                "https://op3.dev/e,pg=23c2d5df-52e2-4e9a-b562-54e0e0123511/music.example.com/a.mp3",
                "https://music.example.com/a.mp3",
            ),
            (
                "https://op3.dev/e/http://example.com/a.mp3",
                "http://example.com/a.mp3",
            ),
            (
                "https://op3.dev/e,pg=abc/https://example.com/a.mp3",
                "https://example.com/a.mp3",
            ),
            ("https://example.com/a.mp3", "https://example.com/a.mp3"),
            ("https://op3.dev/show/abc", "https://op3.dev/show/abc"),
            ("https://op3.dev/embed", "https://op3.dev/embed"),
        ] {
            assert_eq!(plain_address(given), plain, "address {given}");
        }
    }

    #[test]
    fn with_plain_address_keeps_the_prefix_and_its_pg_part() {
        assert_eq!(
            with_plain_address(
                "https://op3.dev/e,pg=abc/music.example.com/a.mp3",
                "https://cdn.example.com/b.mp3"
            ),
            "https://op3.dev/e,pg=abc/cdn.example.com/b.mp3"
        );
        assert_eq!(
            with_plain_address(
                "https://op3.dev/e/http://a.example/a.mp3",
                "http://b.example/b.mp3"
            ),
            "https://op3.dev/e/http://b.example/b.mp3"
        );
        assert_eq!(
            with_plain_address("https://a.example/a.mp3", "https://b.example/b.mp3"),
            "https://b.example/b.mp3"
        );
        let moved = with_plain_address(
            "https://op3.dev/e,pg=abc/a.example/a.mp3",
            "https://b.example/b.mp3",
        );
        assert_eq!(plain_address(&moved), "https://b.example/b.mp3");
    }
}

#[cfg(test)]
mod tests {
    /// The second sentence of a sample format refusal: the formats that
    /// Studio accepts (UI finding 4 of 2026-11-23).
    const SAMPLE_HINT: &str = "Export the file with 16-bit or 24-bit integer samples.";
    use super::*;
    #[test]
    fn kind_of_path_gives_the_kind_of_each_accepted_extension() {
        for name in [
            "a.jpg", "a.jpeg", "a.png", "a.webp", "a.gif", "A.JPG", "x/y.PnG",
        ] {
            assert_eq!(kind_of_path(name), Some(FileKind::Image), "{name}");
        }
        for name in [
            "a.mp3", "a.m4a", "a.flac", "a.ogg", "a.opus", "A.MP3", "x/y.FlAc",
        ] {
            assert_eq!(kind_of_path(name), Some(FileKind::Audio), "{name}");
        }
    }

    #[test]
    fn kind_of_path_gives_lyrics_for_each_lyrics_extension() {
        for name in [
            "a.srt", "a.vtt", "a.txt", "a.json", "a.html", "A.SRT", "x/y.VtT", "a.TXT", "a.Json",
            "a.HTML",
        ] {
            assert_eq!(kind_of_path(name), Some(FileKind::Lyrics), "{name}");
        }
        assert_eq!(FileKind::parse("lyrics"), Some(FileKind::Lyrics));
    }

    #[test]
    fn kind_of_path_gives_no_kind_for_other_files() {
        for name in ["a.xml", "a.wav", "a.srtx", "noextension", "mp3"] {
            assert_eq!(kind_of_path(name), None, "{name}");
        }
    }

    #[test]
    fn strip_leading_track_number_removes_the_number_and_the_separator() {
        assert_eq!(strip_leading_track_number("01 - Song"), "Song");
        assert_eq!(strip_leading_track_number("2. Song"), "Song");
        assert_eq!(strip_leading_track_number("3_Song"), "Song");
        assert_eq!(strip_leading_track_number("Song"), "Song");
        assert_eq!(strip_leading_track_number("42"), "42");
    }

    #[test]
    fn a_file_name_gives_the_track_number_when_the_file_has_no_track_tag() {
        assert_eq!(track_number_or_file_name(None, "01-new-song.wav"), Some(1));
        assert_eq!(track_number_or_file_name(None, "12 - Song.mp3"), Some(12));
        assert_eq!(track_number_or_file_name(None, "3_Song.flac"), Some(3));
        assert_eq!(track_number_or_file_name(None, "Song.mp3"), None);
        assert_eq!(track_number_or_file_name(None, "1999.mp3"), None);
        assert_eq!(track_number_or_file_name(None, "00-intro.mp3"), None);
        let mut tag = Tag::new(TagType::Id3v2);
        tag.set_track(7);
        assert_eq!(
            track_number_or_file_name(Some(&tag), "01-new-song.mp3"),
            Some(7)
        );
    }

    #[test]
    fn title_from_file_name_strips_the_extension_and_the_track_number() {
        assert_eq!(title_from_file_name("01 - Song.mp3"), "Song");
        assert_eq!(title_from_file_name("Song.mp3"), "Song");
    }

    #[test]
    fn format_duration_gives_hh_mm_ss() {
        assert_eq!(format_duration(Duration::from_secs(3_725)), "01:02:05");
    }

    #[test]
    fn sniff_image_reads_the_signature_of_each_accepted_image_type() {
        let dir = tempfile::tempdir().expect("temp dir");

        let png = dir.path().join("a.png");
        fs::write(&png, [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0]).expect("write");
        assert_eq!(sniff_image(&png, "a.png").unwrap(), Some("image/png"));

        let jpeg = dir.path().join("a.jpg");
        fs::write(&jpeg, [0xFF, 0xD8, 0xFF, 0xE0]).expect("write");
        assert_eq!(sniff_image(&jpeg, "a.jpg").unwrap(), Some("image/jpeg"));

        let webp = dir.path().join("a.webp");
        fs::write(&webp, b"RIFF....WEBPVP8 ").expect("write");
        assert_eq!(sniff_image(&webp, "a.webp").unwrap(), Some("image/webp"));

        let gif = dir.path().join("a.gif");
        fs::write(&gif, b"GIF89a\x01\x00\x01\x00").expect("write");
        assert_eq!(sniff_image(&gif, "a.gif").unwrap(), Some("image/gif"));

        let other = dir.path().join("a.bin");
        fs::write(&other, b"not an image").expect("write");
        assert_eq!(sniff_image(&other, "a.bin").unwrap(), None);
    }

    #[test]
    fn a_wav_file_with_float_samples_is_unsupported() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("float.wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(&path, spec).expect("create wav");
        writer.write_sample(0.0_f32).expect("write sample");
        writer.finalize().expect("finalize wav");

        let error = convert_wav(&path, "float.wav", &path).unwrap_err();
        assert_eq!(error.kind(), MediaErrorKind::Unsupported);
    }

    #[test]
    fn a_wav_file_with_32_bit_integer_samples_names_the_accepted_formats() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("t32.wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).expect("create wav");
        writer.write_sample(0_i32).expect("write sample");
        writer.finalize().expect("finalize wav");

        let error = convert_wav(&path, "t32.wav", &path).unwrap_err();
        assert_eq!(error.kind(), MediaErrorKind::Unsupported);
        assert!(
            error.to_string().contains("32-bit") && error.to_string().contains(SAMPLE_HINT),
            "UI finding 4 of 2026-11-23: the refusal of a 32-bit WAV file must name the \
             bit depth and SAMPLE_HINT. Fix convert_wav in crates/core/src/media.rs. Got: {error}"
        );
    }

    #[test]
    fn a_srt_file_with_utf8_text_imports_as_lyrics() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.srt");
        let text = "1\n00:00:01,000 --> 00:00:02,000\nHello \u{e9}\n";
        fs::write(&path, text).expect("write");
        let imported = import(&path, "a.srt").expect("import");
        assert_eq!(imported.kind, ImportedKind::Lyrics);
        assert_eq!(imported.media_type, "application/srt");
        assert_eq!(imported.size, text.len() as u64);
        assert_eq!(imported.file_name, "a.srt");
    }

    #[test]
    fn a_txt_file_that_is_not_utf8_is_unsupported() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.txt");
        fs::write(&path, [0xc3_u8, 0x28, 0xa0, 0xa1]).expect("write");
        let error = import(&path, "a.txt").unwrap_err();
        assert_eq!(error.kind(), MediaErrorKind::Unsupported);
    }
}
