//! How much video memory is free, as far as the system says (Linux): the amdgpu counters in sysfs, `nvidia-smi` for an Nvidia adapter, the
//! free system memory for an adapter that shares it (integrated or software). `None` when nothing tells.

use std::fs;
use std::path::Path;
use std::process::Command;

const PCI_VENDOR_AMD: u32 = 0x1002;
const PCI_VENDOR_NVIDIA: u32 = 0x10de;
const DRM_CARDS: &str = "/sys/class/drm";
const MEMINFO: &str = "/proc/meminfo";
const KIB: u64 = 1024;
const MIB: u64 = 1024 * 1024;

/// The free memory the adapter draws from, in bytes.
pub fn free_video_bytes(info: &wgpu::AdapterInfo) -> Option<u64> {
	match info.device_type {
		wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::Cpu | wgpu::DeviceType::VirtualGpu => {
			free_system_bytes()
		}
		_ => match info.vendor {
			PCI_VENDOR_AMD => free_amd_bytes(info.device),
			PCI_VENDOR_NVIDIA => free_nvidia_bytes(info.device),
			_ => None,
		},
	}
}

fn free_system_bytes() -> Option<u64> {
	let text = fs::read_to_string(MEMINFO).ok()?;
	let line = text.lines().find(|l| l.starts_with("MemAvailable:"))?;
	Some(line.split_whitespace().nth(1)?.parse::<u64>().ok()? * KIB)
}

fn free_amd_bytes(device: u32) -> Option<u64> {
	let cards = fs::read_dir(DRM_CARDS).ok()?;
	cards.flatten().find_map(|card| {
		let dir = card.path().join("device");
		let id = read_number(&dir.join("device"))?;
		if id != u64::from(device) || read_number(&dir.join("vendor"))? != u64::from(PCI_VENDOR_AMD)
		{
			return None;
		}
		let total = read_number(&dir.join("mem_info_vram_total"))?;
		Some(total.saturating_sub(read_number(&dir.join("mem_info_vram_used"))?))
	})
}

fn read_number(path: &Path) -> Option<u64> {
	let text = fs::read_to_string(path).ok()?;
	let text = text.trim();
	match text.strip_prefix("0x") {
		Some(hex) => u64::from_str_radix(hex, 16).ok(),
		None => text.parse().ok(),
	}
}

fn free_nvidia_bytes(device: u32) -> Option<u64> {
	let output = Command::new("nvidia-smi")
		.args([
			"--query-gpu=pci.device_id,memory.free",
			"--format=csv,noheader,nounits",
		])
		.output()
		.ok()?;
	free_for_device(&String::from_utf8_lossy(&output.stdout), device)
}

/// The free memory of the adapter with PCI device id `device`, from the lines `0x2C0210DE, 7773` of `nvidia-smi` (the id then the vendor
/// in one number, free memory in MiB).
fn free_for_device(listing: &str, device: u32) -> Option<u64> {
	listing.lines().find_map(|line| {
		let (id, free) = line.split_once(',')?;
		let id = u32::from_str_radix(id.trim().strip_prefix("0x")?, 16).ok()?;
		(id >> 16 == device).then(|| free.trim().parse::<u64>().ok().map(|mib| mib * MIB))?
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_free_memory_of_the_adapter_with_the_device_id_is_read_from_the_listing() {
		let listing = "0x1F0610DE, 3000\n0x2C0210DE, 7773\n";
		assert_eq!(free_for_device(listing, 0x2C02), Some(7773 * MIB));
		assert_eq!(free_for_device(listing, 0x1F06), Some(3000 * MIB));
		assert_eq!(free_for_device(listing, 0x9999), None);
		assert_eq!(free_for_device("", 0x2C02), None);
	}
}
