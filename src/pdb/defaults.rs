// Copyright (c) 2026 Jan Holthuis <jan.holthuis@rub.de>
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! Default rows for colors, columns, and menus used in Pioneer database exports.
//! This is what Rekordbox inserts when you create a new export without configuring anything.

use super::ext::{ParentId, TagId, TagOrCategory, TagOrCategoryStrings, Unknown7};
use super::io::Database;
use super::offset_array::OffsetArrayContainer;
use super::string::DeviceSQLString;
use super::{Color, ColumnEntry, History, Menu, MenuVisibility, Subtype, Unknown18};
use crate::util::{ColorIndex, MaybeCalculated};
use std::io::{Read, Seek, Write};
use std::num::NonZero;

const DEFAULT_COLORS: &[(u8, ColorIndex, &str)] = &[
    (1, ColorIndex::Pink, "Pink"),
    (2, ColorIndex::Red, "Red"),
    (3, ColorIndex::Orange, "Orange"),
    (4, ColorIndex::Yellow, "Yellow"),
    (5, ColorIndex::Green, "Green"),
    (6, ColorIndex::Aqua, "Aqua"),
    (7, ColorIndex::Blue, "Blue"),
    (8, ColorIndex::Purple, "Purple"),
];

const DEFAULT_COLUMNS: &[(u16, u16, &str)] = &[
    (1, 128, "\u{fffa}GENRE\u{fffb}"),
    (2, 129, "\u{fffa}ARTIST\u{fffb}"),
    (3, 130, "\u{fffa}ALBUM\u{fffb}"),
    (4, 131, "\u{fffa}TRACK\u{fffb}"),
    (5, 133, "\u{fffa}BPM\u{fffb}"),
    (6, 134, "\u{fffa}RATING\u{fffb}"),
    (7, 135, "\u{fffa}YEAR\u{fffb}"),
    (8, 136, "\u{fffa}REMIXER\u{fffb}"),
    (9, 137, "\u{fffa}LABEL\u{fffb}"),
    (10, 138, "\u{fffa}ORIGINAL ARTIST\u{fffb}"),
    (11, 139, "\u{fffa}KEY\u{fffb}"),
    (12, 141, "\u{fffa}CUE\u{fffb}"),
    (13, 142, "\u{fffa}COLOR\u{fffb}"),
    (14, 146, "\u{fffa}TIME\u{fffb}"),
    (15, 147, "\u{fffa}BITRATE\u{fffb}"),
    (16, 148, "\u{fffa}FILE NAME\u{fffb}"),
    (17, 132, "\u{fffa}PLAYLIST\u{fffb}"),
    (18, 152, "\u{fffa}HOT CUE BANK\u{fffb}"),
    (19, 149, "\u{fffa}HISTORY\u{fffb}"),
    (20, 145, "\u{fffa}SEARCH\u{fffb}"),
    (21, 150, "\u{fffa}COMMENTS\u{fffb}"),
    (22, 140, "\u{fffa}DATE ADDED\u{fffb}"),
    (23, 151, "\u{fffa}DJ PLAY COUNT\u{fffb}"),
    (24, 144, "\u{fffa}FOLDER\u{fffb}"),
    (25, 161, "\u{fffa}DEFAULT\u{fffb}"),
    (26, 162, "\u{fffa}ALPHABET\u{fffb}"),
    (27, 170, "\u{fffa}MATCHING\u{fffb}"),
];

const DEFAULT_MENUS: &[(u16, u16, u8, MenuVisibility, u16)] = &[
    (1, 1, 99, MenuVisibility::Hidden, 0),
    (5, 6, 5, MenuVisibility::Hidden, 0),
    (6, 7, 99, MenuVisibility::Hidden, 0),
    (7, 8, 99, MenuVisibility::Hidden, 0),
    (8, 9, 99, MenuVisibility::Hidden, 0),
    (9, 10, 99, MenuVisibility::Hidden, 0),
    (10, 11, 99, MenuVisibility::Hidden, 0),
    (13, 15, 99, MenuVisibility::Hidden, 0),
    (14, 19, 4, MenuVisibility::Hidden, 0),
    (15, 20, 6, MenuVisibility::Hidden, 0),
    (16, 21, 99, MenuVisibility::Hidden, 0),
    (18, 23, 99, MenuVisibility::Hidden, 0),
    (2, 2, 2, MenuVisibility::Visible, 1),
    (3, 3, 3, MenuVisibility::Visible, 2),
    (4, 4, 1, MenuVisibility::Visible, 3),
    (11, 12, 99, MenuVisibility::Visible, 4),
    (17, 5, 99, MenuVisibility::Visible, 5),
    (19, 22, 99, MenuVisibility::Visible, 6),
    (20, 18, 99, MenuVisibility::Visible, 7),
    (27, 26, 99, MenuVisibility::Unknown(2), 8),
    (24, 17, 99, MenuVisibility::Visible, 9),
    (22, 27, 99, MenuVisibility::Visible, 10),
];

/// Insert the default color rows into the database.
pub fn insert_default_colors<RW: Read + Write + Seek>(db: &mut Database<RW>) -> crate::Result<()> {
    for &(id, ref color, name) in DEFAULT_COLORS {
        db.add_row(Color {
            unknown1: 0,
            unknown2: id,
            color: color.clone(),
            unknown3: 0,
            name: DeviceSQLString::new(name)?,
        })?;
    }
    Ok(())
}

/// Insert the default column rows into the database.
pub fn insert_default_columns<RW: Read + Write + Seek>(db: &mut Database<RW>) -> crate::Result<()> {
    for &(id, unknown0, name) in DEFAULT_COLUMNS {
        db.add_row(ColumnEntry {
            id,
            unknown0,
            column_name: DeviceSQLString::new(name)?,
        })?;
    }
    Ok(())
}

/// Insert the default menu rows into the database.
pub fn insert_default_menus<RW: Read + Write + Seek>(db: &mut Database<RW>) -> crate::Result<()> {
    for &(category_id, content_pointer, unknown, ref visibility, sort_order) in DEFAULT_MENUS {
        db.add_row(Menu {
            category_id,
            content_pointer,
            unknown,
            visibility: *visibility,
            sort_order,
        })?;
    }
    Ok(())
}

/// The entries of the second, not understood set of menu entries, in the same form as [`MENU`].
///
/// These are identical in every export written by Rekordbox that we have seen, though a database
/// that has been used holds a different set, so they are not a constant of the format.
const UNKNOWN18: [(u16, u16, MenuVisibility, u8, u16); 17] = [
    (1, 6, MenuVisibility::Hidden, 0, 0),
    (21, 7, MenuVisibility::Hidden, 0, 0),
    (14, 8, MenuVisibility::Hidden, 0, 0),
    (8, 9, MenuVisibility::Hidden, 0, 0),
    (9, 10, MenuVisibility::Hidden, 0, 0),
    (10, 11, MenuVisibility::Hidden, 0, 0),
    (15, 13, MenuVisibility::Hidden, 0, 0),
    (13, 15, MenuVisibility::Hidden, 0, 0),
    (23, 16, MenuVisibility::Hidden, 0, 0),
    (22, 17, MenuVisibility::Hidden, 0, 0),
    (25, 0, MenuVisibility::Visible, 1, 0),
    (26, 1, MenuVisibility::Visible, 2, 0),
    (2, 2, MenuVisibility::Visible, 3, 0),
    (3, 3, MenuVisibility::Visible, 4, 0),
    (5, 4, MenuVisibility::Visible, 5, 0),
    (6, 5, MenuVisibility::Visible, 6, 0),
    (11, 12, MenuVisibility::Visible, 7, 0),
];

/// The tag categories and the tags in them that Rekordbox puts in every export, as
/// `(parent, position, id, is_category, name)`.
///
/// A row with no parent is a category and the rows following it are the tags in it. The ids of
/// the tags look arbitrary, but they are the same in every export written by Rekordbox, so they
/// are part of the tag set rather than made up per export.
const TAGS: [(Option<u32>, u32, u32, bool, &str); 28] = [
    (None, 0, 1, true, "Genre"),
    (Some(1), 0, 2179428034, false, "Acid House"),
    (Some(1), 1, 362712954, false, "Deep House"),
    (Some(1), 2, 4258818180, false, "Techno"),
    (Some(1), 3, 3211305494, false, "Nu Disco"),
    (Some(1), 4, 1837410776, false, "Electro House"),
    (Some(1), 5, 2309293472, false, "Bass Music"),
    (Some(1), 6, 2247489588, false, "Trap"),
    (None, 1, 2, true, "Components"),
    (Some(2), 0, 4044416570, false, "Synth"),
    (Some(2), 1, 168531128, false, "Vocal"),
    (Some(2), 2, 656614702, false, "Beat"),
    (Some(2), 3, 973268804, false, "Sub Bass"),
    (Some(2), 4, 725093373, false, "Percussion"),
    (Some(2), 5, 2739544171, false, "Piano"),
    (Some(2), 6, 2572886564, false, "Dark"),
    (Some(2), 7, 3537040097, false, "Upper"),
    (None, 2, 3, true, "Situation"),
    (Some(3), 0, 3464440893, false, "Main Floor"),
    (Some(3), 1, 3767726207, false, "Second Floor"),
    (Some(3), 2, 1932755035, false, "Lounge"),
    (Some(3), 3, 2178301443, false, "Mid Night"),
    (Some(3), 4, 612436637, false, "Morning"),
    (Some(3), 5, 3188249233, false, "Build up"),
    (Some(3), 6, 1743695786, false, "Peak Time"),
    (Some(3), 7, 946077, false, "Build down"),
    (None, 3, 4, true, "Untitled Column"),
    (Some(4), 0, 701802348, false, "My Comment"),
];

/// The single row of the not understood ext table, which is the same in every known export.
const UNKNOWN7: [u8; Unknown7::BINARY_SIZE as usize] = [
    0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x81, 0xfa, 0xe7, 0x05, 0x03, 0x22, 0x23, 0x24,
    0x25, 0x26, 0x03, 0x03, 0x03, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

const HISTORY_SUBTYPE: u16 = 640;
const HISTORY_VERSION: &str = "1000";
const ROW_SLACK_BYTES: u16 = 8;

/// Adds the entries of the second, not understood set of menu entries.
pub fn insert_default_unknown18<RW: Read + Write + Seek>(
    db: &mut Database<RW>,
) -> crate::Result<()> {
    for (category_id, content_pointer, visibility, sort_order, unknown) in UNKNOWN18 {
        db.add_row(Unknown18 {
            category_id,
            content_pointer,
            visibility,
            sort_order,
            unknown,
        })?;
    }
    Ok(())
}

/// Adds a row recording an export to the history table.
///
/// `date` is the date the export was written, which Rekordbox stores in `YYYY-MM-DD` form, and
/// `num_tracks` is the number of tracks the export holds.
pub fn insert_history<RW: Read + Write + Seek>(
    db: &mut Database<RW>,
    date: &str,
    num_tracks: u32,
) -> crate::Result<()> {
    db.add_row_with_slack(
        History {
            subtype: Subtype(HISTORY_SUBTYPE),
            index_shift: 0,
            num_tracks,
            date: DeviceSQLString::new(date)?,
            version: DeviceSQLString::new(HISTORY_VERSION)?,
            label: DeviceSQLString::empty(),
        },
        ROW_SLACK_BYTES,
    )?;
    Ok(())
}

/// Adds a tag, or a category holding tags, with the id it is given.
///
/// An export holds the tag set of the library it came from, keeping the ids of that library, so
/// a tag is written with the id it already has.
pub fn insert_tag<RW: Read + Write + Seek>(
    db: &mut Database<RW>,
    id: u32,
    parent_id: u32,
    position: u32,
    is_category: bool,
    name: &str,
) -> crate::Result<()> {
    db.add_row_with_slack(
        TagOrCategory {
            subtype: Subtype(TagOrCategory::SUBTYPE),
            // Recorded when the row is stored, from the place it takes in its page.
            index_shift: 0,
            unknown1: 0,
            unknown2: 0,
            parent_id: ParentId(NonZero::new(parent_id)),
            position,
            id: TagId(id),
            raw_is_category: if is_category {
                TagOrCategory::IS_CATEGORY
            } else {
                0
            },
            offsets: OffsetArrayContainer {
                offsets: MaybeCalculated::Calculated,
                inner: TagOrCategoryStrings {
                    name: DeviceSQLString::new(name)?,
                    unknown: DeviceSQLString::empty(),
                },
            },
        },
        ROW_SLACK_BYTES,
    )?;
    Ok(())
}

/// Adds the row of the ext table whose purpose is not understood.
pub fn insert_unknown7<RW: Read + Write + Seek>(db: &mut Database<RW>) -> crate::Result<()> {
    db.add_row(Unknown7 { bytes: UNKNOWN7 })?;
    Ok(())
}

/// Adds the tag categories and tags that tracks can be labelled with.
pub fn insert_default_tags<RW: Read + Write + Seek>(db: &mut Database<RW>) -> crate::Result<()> {
    for (parent, position, id, is_category, name) in TAGS {
        db.add_row_with_slack(
            TagOrCategory {
                subtype: Subtype(TagOrCategory::SUBTYPE),
                // Recorded when the row is stored, from the place it takes in its page.
                index_shift: 0,
                unknown1: 0,
                unknown2: 0,
                parent_id: ParentId(parent.and_then(NonZero::new)),
                position,
                id: TagId(id),
                raw_is_category: if is_category {
                    TagOrCategory::IS_CATEGORY
                } else {
                    0
                },
                offsets: OffsetArrayContainer {
                    offsets: MaybeCalculated::Calculated,
                    inner: TagOrCategoryStrings {
                        name: DeviceSQLString::new(name)?,
                        unknown: DeviceSQLString::empty(),
                    },
                },
            },
            ROW_SLACK_BYTES,
        )?;
    }
    Ok(())
}
