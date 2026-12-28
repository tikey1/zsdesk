//! M1-5 / M1-6 / M1-7 适配层：把既有 Shell 枚举结果投影到 core-ui 自绘列表。
//!
//! 复用 `zsdesk_core::model::view::FileEntry`（由 `zsdesk_windows::enumerate::Win32DirectoryLister`
//! 产出，支持 Unicode / 长路径 / 取消）与 `zsdesk_windows::shell::view_state` 的视图状态，
//! 不另起一套枚举引擎。完整 `IShellPropertyStore` 详细信息列由后续 M1-6 增强补齐；
//! 首版按扩展名推断类型文字、修改时间按 UTC 显示，均如实标注。

use zsdesk_core::model::view::FileEntry;

use crate::coreui::filelist::FileRow;

/// 把 `FileEntry` 批量投影为自绘行。
pub fn rows_from_entries(entries: &[FileEntry]) -> Vec<FileRow> {
    entries
        .iter()
        .map(|e| FileRow {
            name: e.name.clone(),
            size: e.size.unwrap_or(0),
            kind: kind_from_name(&e.name, e.is_dir),
            modified: format_modified_unix_ms(e.modified),
            is_dir: e.is_dir,
            icon: None,
        })
        .collect()
}

/// 按扩展名给出类型文字（首版轻量实现；M1-6 将改读 `IShellPropertyStore`）。
pub fn kind_from_name(name: &str, is_dir: bool) -> String {
    if is_dir {
        return "文件夹".to_string();
    }
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    let kind = match ext.as_str() {
        "txt" | "md" | "log" | "ini" => "文本文档",
        "rs" | "c" | "cpp" | "h" | "py" | "js" | "ts" => "源代码",
        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp" | "svg" => "图片",
        "mp4" | "mkv" | "avi" | "mov" | "wmv" => "视频",
        "mp3" | "wav" | "flac" | "aac" => "音频",
        "zip" | "7z" | "rar" | "tar" | "gz" => "压缩文件",
        "pdf" => "PDF 文档",
        "exe" | "msi" => "应用程序",
        "lnk" => "快捷方式",
        _ => "文件",
    };
    kind.to_string()
}

/// Unix 毫秒 → `YYYY-MM-DD HH:MM`（UTC；本地时区转换待 M1-6 接入）。
pub fn format_modified_unix_ms(ms: Option<u64>) -> String {
    let Some(ms) = ms else { return String::new() };
    let secs = (ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

/// Howard Hinnant 的 days-from-civil 逆变换（公历，无外部依赖）。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (mp as i64 + if mp < 10 { 3 } else { -9 }) as u32;
    (y + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_project_to_rows() {
        let entries = vec![
            FileEntry { name: "docs".into(), is_dir: true, size: None, modified: None, created: None, identity_key: None },
            FileEntry { name: "main.rs".into(), is_dir: false, size: Some(2048), modified: Some(0), created: None, identity_key: None },
        ];
        let rows = rows_from_entries(&entries);
        assert_eq!(rows[0].kind, "文件夹");
        assert_eq!(rows[0].modified, "");
        assert_eq!(rows[1].kind, "源代码");
        assert_eq!(rows[1].size, 2048);
        assert_eq!(rows[1].modified, "1970-01-01 00:00 UTC");
    }

    #[test]
    fn civil_date_epoch_and_leap_year() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(18_993), (2022, 1, 1));
    }
}
