#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod inky_maytoken {
    use ink::prelude::vec::Vec;
    use ink::prelude::string::String;
    use ink::storage::Mapping;
    use ink::H160;

    #[ink(storage)]
    pub struct InkyMayToken {
        total_supply: Balance,
        balances: Mapping<H160, Balance>,
        allowances: Mapping<(H160, H160), Balance>,
        name: String,
        symbol: String,
        decimals: u8,
    }

    #[ink(event)]
    pub struct Transfer {
        #[ink(topic)]
        from: Option<H160>,
        #[ink(topic)]
        to: Option<H160>,
        value: Balance,
    }

    #[ink(event)]
    pub struct Approval {
        #[ink(topic)]
        owner: H160,
        #[ink(topic)]
        spender: H160,
        value: Balance,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum PSP22Error {
        InsufficientBalance,
        InsufficientAllowance,
        ZeroAmount,
        InvalidTransfer,
        InvalidApproval,
        InvalidPermit,
        PermitExpired,
        InvalidSignature,
        MaxSupplyExceeded,
    }

    pub type Result<T> = core::result::Result<T, PSP22Error>;

    impl InkyMayToken {
        #[ink(constructor)]
        pub fn new(
            total_supply: Balance,
            name: String,
            symbol: String,
            decimals: u8,
        ) -> Self {
            let mut balances = Mapping::default();
            let caller = Self::env().caller();
            balances.insert(caller, &total_supply);

            Self::env().emit_event(Transfer {
                from: None,
                to: Some(caller),
                value: total_supply,
            });

            Self {
                total_supply,
                balances,
                allowances: Default::default(),
                name,
                symbol,
                decimals,
            }
        }

        #[ink(message)]
        pub fn total_supply(&self) -> Balance {
            self.total_supply
        }

        #[ink(message)]
        pub fn balance_of(&self, owner: H160) -> Balance {
            self.balances.get(owner).unwrap_or_default()
        }

        #[ink(message)]
        pub fn allowance(&self, owner: H160, spender: H160) -> Balance {
            self.allowances.get((owner, spender)).unwrap_or_default()
        }

        #[ink(message)]
        pub fn transfer(&mut self, to: H160, value: Balance, data: Vec<u8>) -> Result<()> {
            let from = self.env().caller();
            self.transfer_from_to(&from, &to, value, data)
        }

        #[ink(message)]
        pub fn approve(&mut self, spender: H160, value: Balance) -> Result<()> {
            let owner = self.env().caller();
            self.allowances.insert((owner, spender), &value);

            self.env().emit_event(Approval {
                owner,
                spender,
                value,
            });

            Ok(())
        }

        #[ink(message)]
        pub fn transfer_from(&mut self, from: H160, to: H160, value: Balance, data: Vec<u8>) -> Result<()> {
            let caller = self.env().caller();
            let allowance = self.allowance(from, caller);

            if allowance < value {
                return Err(PSP22Error::InsufficientAllowance);
            }

            self.transfer_from_to(&from, &to, value, data)?;
            self.allowances.insert((from, caller), &allowance.saturating_sub(value));

            Ok(())
        }

        #[ink(message)]
        pub fn increase_allowance(&mut self, spender: H160, delta_value: Balance) -> Result<()> {
            let owner = self.env().caller();
            let current_allowance = self.allowance(owner, spender);
            let new_allowance = current_allowance.saturating_add(delta_value);
            
            self.allowances.insert((owner, spender), &new_allowance);
            
            self.env().emit_event(Approval {
                owner,
                spender,
                value: new_allowance,
            });
            
            Ok(())
        }

        #[ink(message)]
        pub fn decrease_allowance(&mut self, spender: H160, delta_value: Balance) -> Result<()> {
            let owner = self.env().caller();
            let current_allowance = self.allowance(owner, spender);
            
            if current_allowance < delta_value {
                return Err(PSP22Error::InsufficientAllowance);
            }
            
            let new_allowance = current_allowance.saturating_sub(delta_value);
            self.allowances.insert((owner, spender), &new_allowance);
            
            self.env().emit_event(Approval {
                owner,
                spender,
                value: new_allowance,
            });
            
            Ok(())
        }

        // PSP-22 Metadata Methods
        #[ink(message)]
        pub fn name(&self) -> Option<String> {
            Some(self.name.clone())
        }

        #[ink(message)]
        pub fn symbol(&self) -> Option<String> {
            Some(self.symbol.clone())
        }

        #[ink(message)]
        pub fn decimals(&self) -> u8 {
            self.decimals
        }

        // Internal helper method
        fn transfer_from_to(&mut self, from: &H160, to: &H160, value: Balance, _data: Vec<u8>) -> Result<()> {
            let from_balance = self.balance_of(*from);

            if from_balance < value {
                return Err(PSP22Error::InsufficientBalance);
            }

            self.balances.insert(from, &from_balance.saturating_sub(value));
            let to_balance = self.balance_of(*to);
            self.balances.insert(to, &to_balance.saturating_add(value));

            self.env().emit_event(Transfer {
                from: Some(*from),
                to: Some(*to),
                value,
            });

            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use ink::env::test::set_caller;

        // test accounts
        fn olu() -> H160 {
            H160::from([0x01; 20]) 
        }

        fn timi() -> H160 {
            H160::from([0x02; 20]) 
        }

        fn mide() -> H160 {
            H160::from([0x04; 20])
        }

        // Helper function
        fn deploy_token(total_supply: Balance) -> InkyMayToken {
            InkyMayToken::new(
                total_supply,
                String::from("Inky May Token"),
                String::from("IMT"),
                18,
            )
        }

        #[ink::test]
        fn deploy_success() {
            let initial_supply = 1000;
            
            set_caller(mide());
            let token = deploy_token(initial_supply);
            
            assert_eq!(token.total_supply(), initial_supply);
            assert_eq!(token.balance_of(mide()), initial_supply);
        }

        #[ink::test]
        fn metadata_success() {
            let initial_supply = 1000;
            
            set_caller(mide());
            let token = deploy_token(initial_supply);
            
            assert_eq!(token.name(), Some(String::from("Inky May Token")));
            assert_eq!(token.symbol(), Some(String::from("IMT")));
            assert_eq!(token.decimals(), 18);
        }

        #[ink::test]
        fn total_supply_success() {
            let initial_supply = 500;
            
            set_caller(mide());
            let token = deploy_token(initial_supply);
            
            assert_eq!(token.total_supply(), initial_supply);
        }

        #[ink::test]
        fn balance_of_success() {
            let initial_supply = 1000;
            
            set_caller(mide());
            let token = deploy_token(initial_supply);
            
            assert_eq!(token.balance_of(mide()), initial_supply);
            assert_eq!(token.balance_of(olu()), 0);
        }

        #[ink::test]
        fn transfer_success() {
            let initial_supply = 1000;
            let transfer_amount = 100;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            let result = token.transfer(timi(), transfer_amount, Vec::new());
            assert!(result.is_ok());
            
            assert_eq!(token.balance_of(mide()), initial_supply - transfer_amount);
            assert_eq!(token.balance_of(timi()), transfer_amount);
        }

        #[ink::test]
        fn transfer_insufficient_balance() {
            let initial_supply = 100;
            let transfer_amount = 200;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            let result = token.transfer(olu(), transfer_amount, Vec::new());
            assert_eq!(result, Err(PSP22Error::InsufficientBalance));
        }

        #[ink::test]
        fn approve_success() {
            let initial_supply = 1000;
            let approve_amount = 100;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            let result = token.approve(olu(), approve_amount);
            assert!(result.is_ok());
            
            assert_eq!(token.allowance(mide(), olu()), approve_amount);
        }

        #[ink::test]
        fn transfer_from_success() {
            let initial_supply = 1000;
            let approve_amount = 200;
            let transfer_amount = 100;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            // mide approves olu to spend tokens
            token.approve(olu(), approve_amount).unwrap();
            
            // olu transfers tokens from mide to timi
            set_caller(olu());
            let result = token.transfer_from(mide(), timi(), transfer_amount, Vec::new());
            assert!(result.is_ok());
            
            assert_eq!(token.balance_of(mide()), initial_supply - transfer_amount);
            assert_eq!(token.balance_of(timi()), transfer_amount);
            assert_eq!(token.allowance(mide(), olu()), approve_amount - transfer_amount);
        }

        #[ink::test]
        fn transfer_from_insufficient_allowance() {
            let initial_supply = 1000;
            let approve_amount = 50;
            let transfer_amount = 100;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            token.approve(olu(), approve_amount).unwrap();
            
            set_caller(olu());
            let result = token.transfer_from(mide(), timi(), transfer_amount, Vec::new());
            assert_eq!(result, Err(PSP22Error::InsufficientAllowance));
        }

        #[ink::test]
        fn increase_allowance_success() {
            let initial_supply = 1000;
            let initial_allowance = 100;
            let increase_amount = 50;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            token.approve(olu(), initial_allowance).unwrap();
            
            let result = token.increase_allowance(olu(), increase_amount);
            assert!(result.is_ok());
            
            assert_eq!(token.allowance(mide(), olu()), initial_allowance + increase_amount);
        }

        #[ink::test]
        fn decrease_allowance_success() {
            let initial_supply = 1000;
            let initial_allowance = 100;
            let decrease_amount = 30;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            token.approve(olu(), initial_allowance).unwrap();
            
            let result = token.decrease_allowance(olu(), decrease_amount);
            assert!(result.is_ok());
            
            assert_eq!(token.allowance(mide(), olu()), initial_allowance - decrease_amount);
        }

        #[ink::test]
        fn decrease_allowance_insufficient_allowance() {
            let initial_supply = 1000;
            let initial_allowance = 50;
            let decrease_amount = 100;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            token.approve(olu(), initial_allowance).unwrap();
            
            let result = token.decrease_allowance(olu(), decrease_amount);
            assert_eq!(result, Err(PSP22Error::InsufficientAllowance));
        }

        

        #[ink::test]
        fn transfer_events_emitted() {
            let initial_supply = 1000;
            let transfer_amount = 100;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            token.transfer(olu(), transfer_amount, Vec::new()).unwrap();
            
            let emitted_events = ink::env::test::recorded_events().into_iter().collect::<Vec<_>>();
            //this would be 2 because of the constructor and the transfer events
            assert_eq!(emitted_events.len(), 2);
        }


        #[ink::test]
        fn multiple_transfers_work() {
            let initial_supply = 1000;
            let transfer1 = 100;
            let transfer2 = 200;
            
            set_caller(mide());
            let mut token = deploy_token(initial_supply);
            
            // First transfer
            token.transfer(olu(), transfer1, Vec::new()).unwrap();
            assert_eq!(token.balance_of(mide()), initial_supply - transfer1);
            assert_eq!(token.balance_of(olu()), transfer1);
            
            // Second transfer
            token.transfer(timi(), transfer2, Vec::new()).unwrap();
            assert_eq!(token.balance_of(mide()), initial_supply - transfer1 - transfer2);
            assert_eq!(token.balance_of(timi()), transfer2);
        }
    }
}
