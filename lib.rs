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
        pub fn new(total_supply: Balance) -> Self {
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
            Some(String::from("Inky May Token"))
        }

        #[ink(message)]
        pub fn symbol(&self) -> Option<String> {
            Some(String::from("IMT"))
        }

        #[ink(message)]
        pub fn decimals(&self) -> u8 {
            18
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
}
