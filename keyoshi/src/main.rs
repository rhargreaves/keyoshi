use yubikit::management::UsbInterface;
use yubikit::platform::device::list_devices;
mod ext;
use ext::OrNone;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let devices = list_devices(UsbInterface::CCID)?;

    for dev in &devices {
        let info = dev.info();
        println!("{}", dev.name());
        println!("  serial:   {}", info.serial.or_none());
        println!("  firmware: {}", info.version_name());
        println!("  form:     {}", info.form_factor);
    }

    Ok(())
}
