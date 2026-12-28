//! Core of musicindex-studio.
//!
//! This crate holds the feed model, the RSS reader and writer, the
//! connectors, the vault and the write pipeline (ADR 0002). It contains no
//! HTTP server code and no UI code, and it depends on no other workspace
//! member. It makes HTTP requests to read remote files.

pub mod account_archive;
pub mod address;
pub mod announce;
pub mod apps;
pub mod assets;
mod audio_replace;
pub mod change_set;
pub mod checked_time;
pub mod collection;
pub mod collections;
pub mod connector;
pub mod datetime;
pub mod default_name;
mod digest;
pub mod discover;
pub mod download;
pub mod duration;
pub mod feed;
pub mod feed_check;
pub mod feed_delete;
pub mod feed_reads;
pub mod feed_retire;
pub mod file_address;
pub mod folder_scan;
pub mod grant;
pub mod grant_vault;
pub mod guid;
pub mod host_backup;
pub mod host_files;
pub mod host_layout;
pub mod host_test;
pub mod inbox;
pub mod inventory;
pub mod keysend;
pub mod library;
pub mod link_state;
pub mod live;
pub mod lookup;
pub mod manual_upload;
pub mod media;
pub mod medium_problem;
pub mod merge;
pub mod migrate;
pub mod missing_file;
pub mod move_link;
pub mod moves;
pub mod msp;
pub mod musicindex;
pub mod net;
pub mod nip46;
pub mod nostr_events;
pub mod outside;
pub mod people;
pub mod person_feed;
pub mod pipeline;
pub mod playlist;
pub mod profiles;
pub mod publisher;
pub mod remote;
pub mod review;
pub mod roles;
pub mod signed_request;
pub mod stream;
pub mod temporary_file;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod text;
pub mod vault;
pub mod web;
pub mod xml;
