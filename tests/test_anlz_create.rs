// Copyright (c) 2026 Jan Holthuis <jan.holthuis@rub.de>
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! Tests for building analysis files instead of reading them.
//!
//! Analysis that a tool works out itself has to be written as the files a player reads, so the
//! sections and the files holding them must be constructible. What they should look like is taken
//! from the analysis files of an export that Rekordbox wrote, so that nothing about the format is
//! restated here.

use binrw::{BinRead, BinWrite};
use rekordcrate::anlz::{
    Beat, BeatGrid, Content, Path, Section, WaveformColorDetail, WaveformColorPreview,
    WaveformDetail, WaveformPreview, ANLZ,
};
use std::io::Cursor;

/// The analysis files of a track of an export written by Rekordbox.
const FIXTURE_DIR: &str = "data/complete_export/demo_tracks/PIONEER/USBANLZ/P016/0000875E";

/// The analysis files of the export, which together hold every kind of section it uses.
const FIXTURES: [&str; 3] = ["ANLZ0000.DAT", "ANLZ0000.EXT", "ANLZ0000.2EX"];

/// Reads an analysis file of the fixture export, as both its bytes and the parsed file.
fn read_fixture(name: &str) -> (Vec<u8>, ANLZ) {
    let path = std::path::Path::new(FIXTURE_DIR).join(name);
    let data = std::fs::read(&path).expect("failed to read the analysis file");
    let anlz = ANLZ::read(&mut Cursor::new(data.as_slice())).expect("failed to parse the file");
    (data, anlz)
}

/// Writes a section, so that what was built can be compared against what Rekordbox wrote.
fn write_section(section: &Section) -> Vec<u8> {
    let mut written = Cursor::new(Vec::new());
    section
        .write_be(&mut written)
        .expect("failed to write the section");
    written.into_inner()
}

/// Takes the one section of a kind out of a file, by the content it holds.
fn take_section(anlz: ANLZ, is_wanted: fn(&Content) -> bool) -> Section {
    anlz.sections
        .into_iter()
        .find(|section| is_wanted(&section.content))
        .expect("the fixture should hold a section of that kind")
}

/// A section built around content must be sized the way Rekordbox sized the same section.
///
/// Every section of every analysis file of the fixture is rebuilt from the content it holds, so
/// this covers each kind the export uses without naming any of them here. Sections of a kind this
/// crate does not know are left out, because the kind they were read as is not kept.
#[test]
fn test_sections_are_sized_as_rekordbox_sized_them() {
    let mut kinds = Vec::new();
    for name in FIXTURES {
        let (_, anlz) = read_fixture(name);
        for section in anlz.sections {
            if matches!(section.content, Content::Unknown(_)) {
                continue;
            }

            let expected = section.header.clone();
            let rebuilt = Section::new(section.content).expect("failed to build the section");
            assert_eq!(
                rebuilt.header, expected,
                "wrong header for a {:?} section of {name}",
                expected.kind
            );
            kinds.push(expected.kind);
        }
    }

    kinds.dedup();
    assert!(
        kinds.len() > 1,
        "the fixtures should cover more than one kind of section"
    );
}

/// Content of a kind this crate does not know cannot be written as a section.
///
/// Such content is read without keeping the kind it was read as, so the section that would hold it
/// cannot name it, and building one has to fail rather than name it something else.
#[test]
fn test_a_section_of_an_unknown_kind_is_refused() {
    let (_, anlz) = read_fixture("ANLZ0000.EXT");
    let section = take_section(anlz, |content| matches!(content, Content::Unknown(_)));

    let error = Section::new(section.content).expect_err("an unknown kind should be refused");
    assert!(
        matches!(error, rekordcrate::Error::IntegrityError(_)),
        "unexpected error: {error:?}"
    );
}

/// A beat grid built from its beats must be the bytes Rekordbox wrote for the same beats.
#[test]
fn test_a_beatgrid_is_built_from_its_beats() {
    let (_, anlz) = read_fixture("ANLZ0000.DAT");
    let section = take_section(anlz, |content| matches!(content, Content::BeatGrid(_)));
    let expected = write_section(&section);

    let Content::BeatGrid(beatgrid) = section.content else {
        unreachable!("the section was just found by its content")
    };
    assert!(!beatgrid.beats.is_empty(), "the fixture should hold beats");

    let rebuilt = Section::new(Content::BeatGrid(BeatGrid::new(beatgrid.beats)))
        .expect("failed to build the beat grid");
    assert_eq!(write_section(&rebuilt), expected);
}

/// A waveform preview built from its columns must be the bytes Rekordbox wrote for them.
#[test]
fn test_a_waveform_preview_is_built_from_its_columns() {
    let (_, anlz) = read_fixture("ANLZ0000.DAT");
    let section = take_section(anlz, |content| {
        matches!(content, Content::WaveformPreview(_))
    });
    let expected = write_section(&section);

    let Content::WaveformPreview(preview) = section.content else {
        unreachable!("the section was just found by its content")
    };
    let rebuilt = Section::new(Content::WaveformPreview(WaveformPreview::new(preview.data)))
        .expect("failed to build the waveform preview");
    assert_eq!(write_section(&rebuilt), expected);
}

/// The path of the audio file must be written the way Rekordbox wrote it.
#[test]
fn test_a_path_is_built_from_the_audio_path() {
    let (_, anlz) = read_fixture("ANLZ0000.DAT");
    let section = take_section(anlz, |content| matches!(content, Content::Path(_)));
    let expected = write_section(&section);

    let Content::Path(path) = &section.content else {
        unreachable!("the section was just found by its content")
    };
    let audio_path = path.path.to_string();
    assert!(
        audio_path.starts_with('/'),
        "the fixture should name a path on the device"
    );

    let rebuilt =
        Section::new(Content::Path(Path::new(&audio_path))).expect("failed to build the path");
    assert_eq!(write_section(&rebuilt), expected);
}

/// The waveforms of an `.EXT` file must be built as the bytes Rekordbox wrote for them.
#[test]
fn test_the_extended_waveforms_are_built_from_their_columns() {
    let (_, anlz) = read_fixture("ANLZ0000.EXT");
    for section in anlz.sections {
        let expected = write_section(&section);
        let rebuilt = match section.content {
            Content::WaveformDetail(detail) => {
                Content::WaveformDetail(WaveformDetail::new(detail.data))
            }
            Content::WaveformColorPreview(preview) => {
                Content::WaveformColorPreview(WaveformColorPreview::new(preview.data))
            }
            Content::WaveformColorDetail(detail) => {
                Content::WaveformColorDetail(WaveformColorDetail::new(detail.data))
            }
            _ => continue,
        };
        let rebuilt = Section::new(rebuilt).expect("failed to build the waveform");
        assert_eq!(write_section(&rebuilt), expected);
    }
}

/// An analysis file built around sections must be sized the way Rekordbox sized the same file.
///
/// The file is rebuilt from the sections it holds, so the sections do not have to be built here
/// for the size the file header records to be checked against a real one.
#[test]
fn test_an_analysis_file_is_sized_as_rekordbox_sized_it() {
    for name in FIXTURES {
        let (data, anlz) = read_fixture(name);
        let rebuilt = ANLZ::new(anlz.sections).expect("failed to build the analysis file");

        let mut written = Cursor::new(Vec::new());
        rebuilt
            .write(&mut written)
            .expect("failed to write the analysis file");
        assert_eq!(written.into_inner(), data, "wrong bytes for {name}");
    }
}

/// An analysis file must be buildable from analysis alone, and hold it again when read back.
///
/// This is what a tool that works out its own analysis needs: no file to copy from, just beats,
/// a waveform and the path of the track they belong to.
#[test]
fn test_an_analysis_file_is_built_from_nothing() {
    let audio_path = "/Contents/UnknownArtist/UnknownAlbum/track.mp3";
    let beats = vec![
        Beat {
            beat_number: 1,
            tempo: 12800,
            time: 500,
        },
        Beat {
            beat_number: 2,
            tempo: 12800,
            time: 969,
        },
    ];
    let preview = vec![Default::default(); 400];

    let sections = vec![
        Section::new(Content::Path(Path::new(audio_path))).expect("failed to build the path"),
        Section::new(Content::BeatGrid(BeatGrid::new(beats))).expect("failed to build the beats"),
        Section::new(Content::WaveformPreview(WaveformPreview::new(preview)))
            .expect("failed to build the waveform"),
    ];
    let anlz = ANLZ::new(sections).expect("failed to build the analysis file");

    let mut written = Cursor::new(Vec::new());
    anlz.write(&mut written)
        .expect("failed to write the analysis file");
    let written = written.into_inner();

    let read_back =
        ANLZ::read(&mut Cursor::new(written.as_slice())).expect("failed to parse what was written");
    assert_eq!(read_back, anlz, "the file should hold what was built");
    assert_eq!(
        read_back.header.total_size as usize,
        written.len(),
        "the file header should record the size of the file"
    );
}
