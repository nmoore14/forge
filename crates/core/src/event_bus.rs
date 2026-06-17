//! In-process event bus used by services and the WebSocket transport.

use crate::events::ForgeEvent;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<ForgeEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    pub fn publish(&self, event: ForgeEvent) -> usize {
        self.sender.send(event).unwrap_or(0)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ForgeEvent> {
        self.sender.subscribe()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(256)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{ForgeEvent, WorkspaceEvent};

    #[tokio::test]
    async fn subscribers_receive_published_events() {
        let bus = EventBus::new(8);
        let mut subscriber = bus.subscribe();

        bus.publish(ForgeEvent::Workspace(WorkspaceEvent::Opened {
            path: "/tmp/forge".into(),
        }));

        let event = subscriber.recv().await.expect("event should be delivered");
        assert_eq!(event.event_type(), "workspace.opened");
    }
}
