use nostr_sdk::prelude::*;
use crate::event_collector::EventsList;
use std::time::Duration;
use futures::future::join_all;
use crate::cli::DeployArgs;

enum CommunicationError {
    ConnectionErr(String, nostr_sdk::client::Error),
    SendErr(String, nostr_sdk::client::Error),
    DisconnectErr(String, nostr_sdk::client::Error),
    SendAndDisconnectErr(String, [nostr_sdk::client::Error; 2])
}

impl std::fmt::Display for CommunicationError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            CommunicationError::ConnectionErr(relay, error) => write!(f, "{}: Connection error - {}", relay, error),
            CommunicationError::SendErr(relay, error) => write!(f, "{}: Sending error - {}", relay, error),
            CommunicationError::DisconnectErr(relay, error) => write!(f, "{}: Disconnecting error - {}", relay, error),
            CommunicationError::SendAndDisconnectErr(relay, error) => write!(f, "{}: Send and Disconnect error - {};{}", relay, error[0], error[1]),
        }
    }
}

pub async fn publish_events(args: DeployArgs, sign_key: Keys) {
    // lets collect all events
    let mut events = crate::event_collector::EventsList::new(sign_key.clone(), args.relays.as_slice());
    events.add_from_path(args.path.as_path());

    if args.print_event {
        println!("Events to publish:");
        for event in events.get_events() {
            let json_event = match event.try_as_pretty_json() {
                Ok(json) => json,
                Err(error) => format!("Error parsing event to json: {}. Skiping", error),
            };

            println!("{}",json_event);
        }
    }

    if args.print {
        println!("Summery of events to pusblish");
        for event in events.get_events() {
            println!("Title: {}, Published: {}, Last Modified {}", 
                event.get_tag_content(TagKind::Title).unwrap(),
                event.get_tag_content(TagKind::PublishedAt).unwrap(),
                event.created_at);
        }
    }

    if args.dry_run {
        return;
    }

    // create the client
    let opts = Options::new()
        .skip_disconnected_relays(true)
        .connection_timeout(Some(Duration::from_secs(10)))
        .send_timeout(Some(Duration::from_secs(5)));
    let client = Client::with_opts(&sign_key, opts);

    // add relays to client
    for url in args.relays.as_slice() {
        // connects to relays sequntially. this can be improved and done in parallel
        match client.add_relay(url).await {
            Err(error) => eprint!("Error adding relay {}: {}", url, error),
            _ => (),
        }
    }

    let mut futures = vec![];

    for relay in args.relays.as_slice() {
        let publish_future = publish_to_relay(relay, &events, &client);
        futures.push(publish_future);
    }

    let results = join_all(futures).await;
    for result in results {
        match result {
            Ok(relay) => println!("{}: Ok!", relay),
            Err(error) => eprintln!("{}", error),
        }
    }

}

async fn publish_to_relay(relay : &str, events : &EventsList, client : &Client) -> Result<String, CommunicationError> {
    let connect_future = client.connect_relay(relay).await;
    match connect_future {
        Err(error) => return Err(CommunicationError::ConnectionErr(relay.to_string(), error)),
        _ => (),
    }

    for event in events.get_events() {
        let send_future = client.send_event_to([relay], event.clone()).await;
        match send_future {
            Err(error) => match client.disconnect_relay(relay).await {
                Err(disconnet_err) => return Err(CommunicationError::SendAndDisconnectErr(relay.to_string(), [error, disconnet_err])),
                _ => return Err(CommunicationError::SendErr(relay.to_string(), error)),
            }
            _ => (),
        }
    }

    let disconnect_future = client.disconnect_relay(relay).await;
    match disconnect_future {
        Err(error) => return Err(CommunicationError::DisconnectErr(relay.to_string(), error)),
        _ => Ok(relay.to_string()),
    }

}