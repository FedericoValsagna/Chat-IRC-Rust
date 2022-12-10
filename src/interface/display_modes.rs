#[derive(Clone)]
/// Sets the mode in which the app handles the NAMES message
pub enum NamesDisplayMode {
    /// This mode is to show the channels that the user is joined in the channels list
    JoinedChannels,
    /// This mode is to show the nicks of the members of a current channel
    NicksOfChannels,
    /// This mode is to show the list of available channels to join
    AvailableChannels,
}
