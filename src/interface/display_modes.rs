#[derive(Clone)]
// Sets the mode in which the app handles the NAMES message
pub enum NamesDisplayMode {
    JoinedChannels,
    NicksOfChannels,
    AvailableChannels,
}
