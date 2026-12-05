#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! PORTLGuardLite — ink! 5.x draft for pallet-contracts.
//! Draft based on the behavior confirmed so far: deployer is owner; owner can
//! pause/unpause; protected_action is blocked while paused; successful calls
//! emit SecurityAlert("Protected action executed"). The original Solidity
//! behavior has been located and compared; generated metadata/topics and
//! transaction-level revert behavior still require validation. This draft has
//! not yet been compiled against PortalDot's runtime/toolchain.

#[ink::contract]
mod portlguard_lite {
    use ink::prelude::string::String;

    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error {
        NotOwner,
        AlreadyPaused,
        NotPaused,
        ContractPaused,
    }

    pub type Result<T> = core::result::Result<T, Error>;

    #[ink(event)]
    pub struct SecurityAlert {
        #[ink(topic)]
        user: AccountId,
        action: String,
    }

    #[ink(event)]
    pub struct Paused {
        #[ink(topic)]
        by: AccountId,
    }

    #[ink(event)]
    pub struct Unpaused {
        #[ink(topic)]
        by: AccountId,
    }

    #[ink(storage)]
    pub struct PortlGuardLite {
        owner: AccountId,
        paused: bool,
    }

    impl PortlGuardLite {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                owner: Self::env().caller(),
                paused: false,
            }
        }

        #[ink(message)]
        pub fn owner(&self) -> AccountId {
            self.owner
        }

        // Matches the public paused state getter in the Solidity contract.
        #[ink(message)]
        pub fn paused(&self) -> bool {
            self.paused
        }

        #[ink(message)]
        pub fn pause(&mut self) -> Result<()> {
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(Error::NotOwner);
            }
            if self.paused {
                return Err(Error::AlreadyPaused);
            }

            self.paused = true;
            self.env().emit_event(Paused { by: caller });
            Ok(())
        }

        #[ink(message)]
        pub fn unpause(&mut self) -> Result<()> {
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(Error::NotOwner);
            }
            if !self.paused {
                return Err(Error::NotPaused);
            }

            self.paused = false;
            self.env().emit_event(Unpaused { by: caller });
            Ok(())
        }

        // No counter or fund movement: the original function emits this event.
        #[ink(message)]
        pub fn protected_action(&mut self) -> Result<()> {
            if self.paused {
                return Err(Error::ContractPaused);
            }

            let caller = self.env().caller();
            self.env().emit_event(SecurityAlert {
                user: caller,
                action: String::from("Protected action executed"),
            });
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use ink::prelude::vec::Vec;

        fn accounts() -> ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment> {
            ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
        }

        fn set_caller(account: AccountId) {
            ink::env::test::set_caller::<ink::env::DefaultEnvironment>(account);
        }

        #[ink::test]
        fn protected_action_works_when_active() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.protected_action(), Ok(()));
        }

        #[ink::test]
        fn protected_action_blocked_when_paused() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.pause(), Ok(()));
            assert!(contract.paused());
            assert_eq!(contract.protected_action(), Err(Error::ContractPaused));
        }

        #[ink::test]
        fn protected_action_works_after_unpause() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.pause(), Ok(()));
            assert_eq!(contract.unpause(), Ok(()));
            assert_eq!(contract.protected_action(), Ok(()));
        }

        #[ink::test]
        fn only_owner_can_pause_and_unpause() {
            let mut contract = PortlGuardLite::new();
            set_caller(accounts().bob);
            assert_eq!(contract.pause(), Err(Error::NotOwner));
            assert_eq!(contract.unpause(), Err(Error::NotOwner));
            assert!(!contract.paused());
        }

        #[ink::test]
        fn double_pause_and_double_unpause_are_rejected() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.unpause(), Err(Error::NotPaused));
            assert_eq!(contract.pause(), Ok(()));
            assert_eq!(contract.pause(), Err(Error::AlreadyPaused));
        }

        #[ink::test]
        fn protected_action_emits_security_alert() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.protected_action(), Ok(()));
            let events = ink::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(events.len(), 1);
        }

        #[ink::test]
        fn pause_and_unpause_emit_events() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.pause(), Ok(()));
            assert_eq!(contract.unpause(), Ok(()));
            let events = ink::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(events.len(), 2);
        }


        #[ink::test]
        fn failed_calls_do_not_emit_success_events_in_unit_environment() {
            let mut contract = PortlGuardLite::new();

            // Calling unpause while already active must not emit Unpaused.
            assert_eq!(contract.unpause(), Err(Error::NotPaused));
            let events_after_invalid_unpause =
                ink::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(events_after_invalid_unpause.len(), 0);

            // A non-owner cannot pause the contract or emit Paused.
            set_caller(accounts().bob);
            assert_eq!(contract.pause(), Err(Error::NotOwner));
            assert!(!contract.paused());
            let events_after_non_owner_pause =
                ink::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(events_after_non_owner_pause.len(), 0);
        }

        #[ink::test]
        fn paused_protected_action_does_not_emit_security_alert() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.pause(), Ok(()));
            let events_before_action =
                ink::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(events_before_action.len(), 1);

            assert_eq!(contract.protected_action(), Err(Error::ContractPaused));
            let events_after_action =
                ink::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(events_after_action.len(), 1);
        }

        #[ink::test]
        fn non_owner_cannot_change_paused_state() {
            let mut contract = PortlGuardLite::new();
            assert_eq!(contract.pause(), Ok(()));
            assert!(contract.paused());

            set_caller(accounts().bob);
            assert_eq!(contract.unpause(), Err(Error::NotOwner));
            assert!(contract.paused());
        }

        #[ink::test]
        fn constructor_sets_deployer_as_owner_and_starts_unpaused() {
            let caller = accounts().alice;
            set_caller(caller);
            let contract = PortlGuardLite::new();
            assert_eq!(contract.owner(), caller);
            assert!(!contract.paused());
        }
    }
}
