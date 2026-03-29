#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Event {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub date: u64,           // Scheduled timestamp
    pub organizer: Address,
    pub participant_count: u32,
}

const EVENT_DATA: Symbol = symbol_short!("EVENTS");

#[contract]
pub struct EventReminderContract;

#[contractimpl]
impl EventReminderContract {
    /// Create a new community event
    pub fn create_event(env: Env, organizer: Address, title: String, description: String, date: u64) -> u64 {
        organizer.require_auth();
        
        let mut events: Vec<Event> = env.storage().instance().get(&EVENT_DATA).unwrap_or(Vec::new(&env));
        
        let id = env.prng().gen::<u64>();
        let event = Event {
            id,
            title,
            description,
            date,
            organizer,
            participant_count: 0,
        };
        
        events.push_back(event);
        env.storage().instance().set(&EVENT_DATA, &events);
        
        id
    }

    /// Join an existing event
    pub fn join_event(env: Env, id: u64) {
        let mut events: Vec<Event> = env.storage().instance().get(&EVENT_DATA).unwrap_or(Vec::new(&env));
        let mut found = false;

        for i in 0..events.len() {
            let mut event = events.get(i).unwrap();
            if event.id == id {
                event.participant_count += 1;
                events.set(i, event);
                found = true;
                break;
            }
        }

        if !found {
            panic!("Event not found");
        }

        env.storage().instance().set(&EVENT_DATA, &events);
    }

    /// Retrieve all events
    pub fn get_all_events(env: Env) -> Vec<Event> {
        env.storage().instance().get(&EVENT_DATA).unwrap_or(Vec::new(&env))
    }

    /// Get events scheduled for the future
    pub fn get_upcoming_events(env: Env) -> Vec<Event> {
        let events: Vec<Event> = env.storage().instance().get(&EVENT_DATA).unwrap_or(Vec::new(&env));
        let mut upcoming = Vec::new(&env);
        let current_time = env.ledger().timestamp();
        
        for i in 0..events.len() {
            let event = events.get(i).unwrap();
            if event.date > current_time {
                upcoming.push_back(event);
            }
        }
        
        upcoming
    }

    /// Remove an event (Only by organizer)
    pub fn cancel_event(env: Env, organizer: Address, id: u64) {
        organizer.require_auth();
        
        let mut events: Vec<Event> = env.storage().instance().get(&EVENT_DATA).unwrap_or(Vec::new(&env));
        
        for i in 0..events.len() {
            let event = events.get(i).unwrap();
            if event.id == id {
                if event.organizer != organizer {
                    panic!("Only the organizer can cancel this event");
                }
                events.remove(i);
                env.storage().instance().set(&EVENT_DATA, &events);
                return;
            }
        }
        panic!("Event not found");
    }
}