//! GPU property query (KBASE_IOCTL_GET_GPUPROPS).
//!
//! The kernel packs the properties as pairs of a `__u32` key (low two bits:
//! value size 0=u8 1=u16 2=u32 3=u64, little-endian) and a tightly packed
//! value. Keys are the KBASE_GPUPROP_* constants from mali_kbase_ioctl.h.

use std::collections::BTreeMap;

use crate::ioctl as k;

#[derive(Clone, Debug, Default)]
pub struct GpuProps {
    map: BTreeMap<u32, u64>,
}

impl GpuProps {
    /// Parse one GET_GPUPROPS buffer (as filled by the kernel).
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let mut map = BTreeMap::new();
        let mut i = 0;
        while i < data.len() {
            let rest = data.len() - i;
            if rest < 4 {
                return Err(format!("gpuprops: trailing {rest} bytes"));
            }
            let key = u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
            let len = 1 << (key & 3);
            if rest - 4 < len {
                return Err(format!("gpuprops: key {:#x} value truncated", key >> 2));
            }
            let start = i + 4;
            let value = match len {
                1 => data[start] as u64,
                2 => u16::from_le_bytes(data[start..start + 2].try_into().unwrap()) as u64,
                4 => u32::from_le_bytes(data[start..start + 4].try_into().unwrap()) as u64,
                _ => u64::from_le_bytes(data[start..start + 8].try_into().unwrap()),
            };
            map.insert(key >> 2, value);
            i = start + len;
        }
        Ok(Self { map })
    }

    pub fn get(&self, key: u32) -> Option<u64> {
        self.map.get(&key).copied()
    }

    /// Product id: 0x7012 for Mali-G72 (panfrost model table).
    pub fn product_id(&self) -> Option<u32> {
        self.get(k::GPUPROP_PRODUCT_ID).map(|v| v as u32)
    }

    /// "r38p1" style revision from the dedicated revision properties.
    pub fn revision(&self) -> Option<String> {
        let major = self.get(k::GPUPROP_MAJOR_REVISION)?;
        let minor = self.get(k::GPUPROP_MINOR_REVISION)?;
        Some(format!("r{major}p{minor}"))
    }

    pub fn max_frequency_khz(&self) -> Option<u32> {
        self.get(k::GPUPROP_GPU_FREQ_KHZ_MAX).map(|v| v as u32)
    }

    pub fn num_exec_engines(&self) -> Option<u8> {
        self.get(k::GPUPROP_NUM_EXEC_ENGINES).map(|v| v as u8)
    }

    pub fn js_present(&self) -> Option<u64> {
        self.get(k::GPUPROP_RAW_JS_PRESENT)
    }

    /// Best-effort product name for known Bifrost/Midgard ids (panfrost's
    /// model table); other ids print as Mali 0xNNNN.
    pub fn product_name(&self) -> String {
        match self.product_id() {
            Some(0x7501) => "Mali-T760".into(),
            Some(0x7520) => "Mali-T860".into(),
            Some(0x7010) => "Mali-G71".into(),
            Some(0x7012) => "Mali-G72".into(),
            // Samsung's Bifrost-Exynos integration of the G72 (Exynos 9610/9611).
            Some(0x6221) => "Mali-G72 (tBEx)".into(),
            Some(0x7021) => "Mali-G51".into(),
            Some(0x7023) => "Mali-G52".into(),
            Some(0x7031) => "Mali-G76".into(),
            Some(0x7093) => "Mali-G31".into(),
            Some(id) => format!("Mali {id:#x}"),
            None => "Mali (unknown product)".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push(buf: &mut Vec<u8>, key: u32, size: u32, value: u64) {
        buf.extend_from_slice(&((key << 2) | size).to_le_bytes());
        match 1 << size {
            1 => buf.push(value as u8),
            2 => buf.extend((value as u16).to_le_bytes()),
            4 => buf.extend((value as u32).to_le_bytes()),
            _ => buf.extend(value.to_le_bytes()),
        }
    }

    #[test]
    fn parses_packed_key_value_pairs() {
        let mut data = Vec::new();
        push(&mut data, k::GPUPROP_PRODUCT_ID, k::GPUPROP_VALUE_SIZE_U16, 0x7012);
        push(&mut data, k::GPUPROP_MAJOR_REVISION, k::GPUPROP_VALUE_SIZE_U16, 38);
        push(&mut data, k::GPUPROP_MINOR_REVISION, k::GPUPROP_VALUE_SIZE_U16, 1);
        push(&mut data, k::GPUPROP_NUM_EXEC_ENGINES, k::GPUPROP_VALUE_SIZE_U8, 3);
        push(&mut data, k::GPUPROP_RAW_JS_PRESENT, k::GPUPROP_VALUE_SIZE_U64, 0xFF);
        let props = GpuProps::parse(&data).unwrap();
        assert_eq!(props.product_name(), "Mali-G72");
        assert_eq!(props.revision().as_deref(), Some("r38p1"));
        assert_eq!(props.num_exec_engines(), Some(3));
        assert_eq!(props.js_present(), Some(0xFF));
        assert_eq!(props.get(99), None);
    }

    #[test]
    fn rejects_truncated_buffers() {
        assert!(GpuProps::parse(&[0x11]).is_err());
        // Key announcing a u64 value but only 3 bytes following.
        assert!(GpuProps::parse(&[0x07, 0x80, 0x00, 0x00, 1, 2, 3]).is_err());
    }
}
