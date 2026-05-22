#![no_std]
use soroban_sdk::{contract, contractimpl, token, Address, Env};

#[contract]
pub struct MedicalEquipmentEscrow;

#[contractimpl]
impl MedicalEquipmentEscrow {
    /// BƯỚC 1: Phòng khám (Clinic) đặt cọc tiền để mượn thiết bị y tế
    pub fn deposit_collateral(env: Env, clinic: Address, token: Address, amount: i128) {
        // Bắt buộc phòng khám phải ký xác nhận giao dịch để trừ tiền
        clinic.require_auth(); 
        
        // Chuyển tiền cọc từ ví của phòng khám vào kho lưu trữ của Smart Contract
        let client = token::Client::new(&env, &token);
        client.transfer(&clinic, &env.current_contract_address(), &amount);

        // Ghi lại số tiền cọc này vào sổ cái blockchain (tương đương lệnh INSERT trong CSDL)
        env.storage().persistent().set(&clinic, &amount);
    }

    /// BƯỚC 2A: Trả máy an toàn -> Bệnh viện xác nhận và hoàn cọc cho phòng khám
    pub fn return_equipment(env: Env, hospital: Address, clinic: Address, token: Address) {
        // Bắt buộc bệnh viện (Admin) ký xác nhận đã nhận lại thiết bị nguyên vẹn
        hospital.require_auth(); 
        
        // Truy xuất số tiền phòng khám đã cọc
        let amount: i128 = env.storage().persistent().get(&clinic).unwrap_or(0);
        
        if amount > 0 {
            // Hoàn trả tiền từ Contract về lại ví của phòng khám
            let client = token::Client::new(&env, &token);
            client.transfer(&env.current_contract_address(), &clinic, &amount);
            
            // Xóa bản ghi cọc tiền (tương đương lệnh DELETE) để kết thúc vòng đời mượn thiết bị
            env.storage().persistent().remove(&clinic);
        }
    }

    /// BƯỚC 2B: Máy bị hỏng/mất -> Bệnh viện thu hồi tiền cọc để bù đắp rủi ro
    pub fn claim_collateral(env: Env, hospital: Address, clinic: Address, token: Address) {
        // Bắt buộc bệnh viện (Admin) ký xác nhận sự cố
        hospital.require_auth();
        
        let amount: i128 = env.storage().persistent().get(&clinic).unwrap_or(0);
        
        if amount > 0 {
            // Chuyển thẳng số tiền cọc từ Contract vào ví của bệnh viện
            let client = token::Client::new(&env, &token);
            client.transfer(&env.current_contract_address(), &hospital, &amount);
            
            // Xóa bản ghi cọc tiền
            env.storage().persistent().remove(&clinic);
        }
    }
}