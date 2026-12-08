use crate::model::OperationError;

pub const PORT_NAME: &str = "fender-studio-pro-mcp";

#[cfg(target_os = "macos")]
pub struct MidiWakeup {
    source: coremidi::VirtualSource,
    _client: coremidi::Client,
}

#[cfg(target_os = "macos")]
impl MidiWakeup {
    pub fn new(profile: &str) -> Result<Self, OperationError> {
        let client = coremidi::Client::new(PORT_NAME).map_err(|e| {
            OperationError::new("midi_unavailable", format!("CoreMIDI client status {e}"))
        })?;
        let source = client.virtual_source(PORT_NAME).map_err(|e| {
            OperationError::new("midi_unavailable", format!("Virtual source status {e}"))
        })?;
        let uid = profile.bytes().fold(0x465350u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(16_777_619)
        }) & 0x7fff_ffff;
        source
            .set_property_integer("uniqueID", uid as i32)
            .map_err(|e| {
                OperationError::new(
                    "midi_identity",
                    format!("Cannot set stable endpoint ID: {e}"),
                )
            })?;
        Ok(Self {
            source,
            _client: client,
        })
    }

    pub fn nudge(&mut self) -> Result<(), OperationError> {
        let packets = coremidi::PacketBuffer::new(0, &[0x90, 119, 127, 0x90, 119, 0]);
        self.source
            .received(&packets)
            .map_err(|e| OperationError::new("midi_send", format!("MIDIReceived status {e}")))
    }
}

#[cfg(windows)]
pub struct MidiWakeup {
    connection: midir::MidiOutputConnection,
}

#[cfg(windows)]
impl MidiWakeup {
    pub fn new(_profile: &str) -> Result<Self, OperationError> {
        let output = midir::MidiOutput::new(PORT_NAME)
            .map_err(|e| OperationError::new("midi_unavailable", e.to_string()))?;
        let mut ports = output
            .ports()
            .into_iter()
            .filter(|port| output.port_name(port).is_ok_and(|name| name == PORT_NAME));
        let port = ports.next().ok_or_else(|| OperationError::new(
            "midi_unavailable",
            format!("Create a dedicated Windows MIDI loopback port named {PORT_NAME} and start its provider"),
        ))?;
        if ports.next().is_some() {
            return Err(OperationError::new(
                "midi_identity",
                "Multiple outputs match the bridge port name",
            ));
        }
        let connection = output
            .connect(&port, PORT_NAME)
            .map_err(|e| OperationError::new("midi_unavailable", e.to_string()))?;
        Ok(Self { connection })
    }

    pub fn nudge(&mut self) -> Result<(), OperationError> {
        for velocity in [127, 0] {
            self.connection
                .send(&[0x90, 119, velocity])
                .map_err(|e| OperationError::new("midi_send", e.to_string()))?;
        }
        Ok(())
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub struct MidiWakeup;

#[cfg(not(any(target_os = "macos", windows)))]
impl MidiWakeup {
    pub fn new(_profile: &str) -> Result<Self, OperationError> {
        Err(OperationError::new(
            "unsupported_platform",
            "Native MIDI control requires macOS or Windows",
        ))
    }

    pub fn nudge(&mut self) -> Result<(), OperationError> {
        Err(OperationError::new(
            "unsupported_platform",
            "Native MIDI control requires macOS or Windows",
        ))
    }
}
