use crate::contracts::clmm::msgs::{
    MoonClmmJettonSwapFulfillPayloadV2Msg, MoonClmmJettonSwapPayloadMsg, MoonClmmJettonSwapPayloadV2Msg,
    MoonClmmSwapFulfillMsg, MoonClmmSwapFulfillV2Msg, MoonClmmSwapMsg, MoonClmmSwapV2Msg,
    MoonClmmTransferNotificationMsg,
};
use fastnum::U256;
use std::str::FromStr;
use ton::ton_core::{
    cell::TonCell,
    traits::tlb::TLB,
    types::{TonAddress, tlb_core::TLBCoins},
};

// range0_USDT (0:840ea0fa6decae7d6926b42127916e3dd1970e655ae992a445edf92a9fd399c8), upgraded to v2 on 2026-12-18.
//
// Native TON swap v2 (0xd151210f, min_out = 2_470_710, no next_fulfill/next_reject).
// https://tonviewer.com/transaction/0508569987a82d6eee1687478d56ff98212e3407d525c74a2e1b61a9bf9eac94
const NATIVE_TON_SWAP_V2_IN_BOC: &str = "b5ee9c720101010100580000abd151210f0001a29ca7986f024cf6ed17e801c0f5219461091525c29349dae16994e8961caa6867340923f67a04b2951b3830000000000000000000000000000000000000000000000000000000000000000064b666c4";

// Native TON swap v2 refund (0xd151210f -> 0xff32da99, non-zero sqrt_price_limit, min_out, next_fulfill + next_reject).
// https://tonviewer.com/transaction/8e5eef34c85b9d20fe2a41cfa9e52216193ddd75062ab010a7e37590c7ec1621
const NATIVE_TON_SWAP_V2_REFUND_IN_BOC: &str = "b5ee9c7201010201007f0002add151210f0000000000000000501b04e9f198003f08c4b909552282f5de19d72a0d60e71a96b9967c7bbb0ca01dd8c791c2729e000000000000000000000000000000000da2afbcd6225857d6d52472af98a76269cd68bc010100438003f08c4b909552282f5de19d72a0d60e71a96b9967c7bbb0ca01dd8c791c2729e8";

// Jetton swap v2 (0x7362d09c carrying forward_payload 0xd151210f, out 0x9d142643 with swap_params = None).
// https://tonviewer.com/transaction/abc9212321c824fc1ecf5239e695bcb01b45c82fc0aa08ad871bc4ece8f28417
const JETTON_SWAP_V2_IN_BOC: &str = "b5ee9c720101020100830001647362d09c00000000000f0042402d9aebf8016c7545eeedc284992f7a93ab5ea4b1511ddd6d1cafae748c9e0b91c0facd87c9010097d151210f8016c7545eeedc284992f7a93ab5ea4b1511ddd6d1cafae748c9e0b91c0facd87c8000000000000000000000000000000000dac1378e0d45814ed608bf2e62e6e6ea1f473d55ec40";
// https://tonviewer.com/transaction/abc9212321c824fc1ecf5239e695bcb01b45c82fc0aa08ad871bc4ece8f28417
const JETTON_SWAP_V2_OUT_FULFILL_BOC: &str = "b5ee9c720101010100140000239d14264300000000000f004250fa511df684";

// Jetton swap v2 refund (0x7362d09c carrying forward_payload 0xd151210f, out 0x0f8a7ea5 refund 0xff32da99).
// https://tonviewer.com/transaction/549bb74d33e7830f094eb71c37400cc98dc475c0f50a551c527ad7f946499b70
const JETTON_SWAP_V2_REFUND_IN_BOC: &str = "b5ee9c720101020100830001647362d09c0000000000852600402dd5383800912a7bf8ddb6515de252d06bffdbfd490724c242091f39d0c667247b544ee52b010097d151210f800912a7bf8ddb6515de252d06bffdbfd490724c242091f39d0c667247b544ee52a0000000000000000000000000000000000000000000000000000000000000000a1f9a34952640";

// Jetton swap v2 carrying next_fulfill and next_reject refs (3 cells total).
// https://tonviewer.com/transaction/794cdf38f37b7b76836f9cbc3dc4e1051a0611ae7ecadc632a15f7362a42a710
const JETTON_SWAP_V2_WITH_REFS_IN_BOC: &str = "b5ee9c720101030100a80001627362d09c0001a29c8f2665013a0cfe78000fc18c6a23751fd8d06d813250cdf4043700b07d820dccaa82b9eccfa2952e6f010297d151210f801c0f5219461091525c29349dae16994e8961caa6867340923f67a04b2951b38300000000000000000000000000000000000000000000000000000000000000000a06ed5a2907c002020043801c0f5219461091525c29349dae16994e8961caa6867340923f67a04b2951b38308";

// Multi-hop fulfill v2 (0x9d142643 with swap_params = Some(TonSwapParamsV2), next_fulfill + next_reject).
// https://tonviewer.com/transaction/a24a23e65c5052e3a55048872bfd17c2c9477afe81ec5c03377e963c0876a36c
const MULTIHOP_FULFILL_V2_IN_BOC: &str = "b5ee9c720101030100880001239d142643003c0fe80f1ff004502889813a8c0102955029425681f801ddb87a80b55b395445102b31d231195a9b2150e00b4d02d2170f34b81cf000f600000000000000000000000000000000000000000000000000000000000000007001669c02020043801ddb87a80b55b395445102b31d231195a9b2150e00b4d02d2170f34b81cf000f68";

// Pre-upgrade multi-hop fulfill v1 (0x9d142643 with swap_params = Some(TonSwapParams), no min_out).
// https://tonviewer.com/transaction/e6cba4dac0dfa8fae2798461a0c9f2e4a11d0257b33e046380fd0dba1f73b364
const MULTIHOP_FULFILL_V1_IN_BOC: &str = "b5ee9c720101030100850001239d142643000001a251aacedc505ac51b3a6c01028f5059bd5a8f480153269533638271cb942c62ddfde8cb96e2288824484297d371c1934fb0fa0c0c000000000000000000000000000000000e4083b043b77eca7b926747a96fb065c00202004380153269533638271cb942c62ddfde8cb96e2288824484297d371c1934fb0fa0c0d0";

fn assert_roundtrip_eq<T: TLB>(value: &T, original_boc_hex: &str) -> anyhow::Result<()> {
    let original = TonCell::from_boc_hex(original_boc_hex)?;
    let reencoded = value.to_cell()?;
    assert_eq!(reencoded.hash()?, original.hash()?);
    assert_eq!(reencoded.to_boc()?, original.to_boc()?);
    Ok(())
}

#[test]
fn test_clmm_v2_native_ton_swap_mainnet() -> anyhow::Result<()> {
    let cell = TonCell::from_boc_hex(NATIVE_TON_SWAP_V2_IN_BOC)?;
    let msg = MoonClmmSwapV2Msg::from_cell(&cell)?;
    assert_eq!(msg.query_id, 460_268_687_093_506);
    assert_eq!(msg.swap_params.swap_amount, TLBCoins::new(3_480_146_302));
    assert_eq!(
        msg.swap_params.excess,
        TonAddress::from_str("0:e07a90ca30848a92e149a4ed70b4ca744b0e5534339a0491fb3d02594a8d9c18")?
    );
    assert_eq!(msg.swap_params.sqrt_price_limit, U256::ZERO);
    assert_eq!(msg.swap_params.min_out, TLBCoins::new(2_470_710));
    assert!(msg.swap_params.next_fulfill.is_none());
    assert!(msg.swap_params.next_reject.is_none());
    assert_roundtrip_eq(&msg, NATIVE_TON_SWAP_V2_IN_BOC)?;
    Ok(())
}

#[test]
fn test_clmm_v2_native_ton_swap_refund_with_refs_mainnet() -> anyhow::Result<()> {
    let cell = TonCell::from_boc_hex(NATIVE_TON_SWAP_V2_REFUND_IN_BOC)?;
    let msg = MoonClmmSwapV2Msg::from_cell(&cell)?;
    assert_eq!(msg.query_id, 0);
    assert_eq!(msg.swap_params.swap_amount, TLBCoins::new(7_252_909_849));
    assert_eq!(
        msg.swap_params.excess,
        TonAddress::from_str("0:1f84625c84aa91417aef0ceb9506b0738d4b5ccb3e3ddd86500eec63c8e1394f")?
    );
    assert_eq!(
        msg.swap_params.sqrt_price_limit,
        U256::from_str("9062340209566526457911689476957819825")?
    );
    assert_eq!(msg.swap_params.min_out, TLBCoins::new(5_139_269));
    assert!(msg.swap_params.next_fulfill.is_some());
    assert!(msg.swap_params.next_reject.is_some());
    assert_eq!(msg.swap_params.next_fulfill, msg.swap_params.next_reject);
    assert_roundtrip_eq(&msg, NATIVE_TON_SWAP_V2_REFUND_IN_BOC)?;
    Ok(())
}

#[test]
fn test_clmm_v2_jetton_swap_and_fulfill_mainnet() -> anyhow::Result<()> {
    let in_cell = TonCell::from_boc_hex(JETTON_SWAP_V2_IN_BOC)?;
    let notify = MoonClmmTransferNotificationMsg::from_cell(&in_cell)?;
    assert_eq!(notify.query_id, 983_106);
    assert_eq!(notify.amount, TLBCoins::new(47_820_479));
    let sender = TonAddress::from_str("0:b63aa2f776e1424c97bd49d5af5258a88eeeb68e57d73a464f05c8e07d66c3e4")?;
    assert_eq!(notify.sender, sender);
    let forward = notify
        .forward_payload
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing forward_payload"))?;
    let payload = MoonClmmJettonSwapPayloadV2Msg::from_cell(forward)?;
    assert_eq!(payload.swap_params.excess, sender);
    assert_eq!(
        payload.swap_params.sqrt_price_limit,
        U256::from_str("9086716973807609110672549708895303479")?
    );
    assert_eq!(payload.swap_params.min_out, TLBCoins::new(67_169_594_102));
    assert!(payload.swap_params.next_fulfill.is_none());
    assert!(payload.swap_params.next_reject.is_none());
    assert_eq!(payload.to_cell()?.to_boc()?, forward.to_boc()?);
    assert_roundtrip_eq(&notify, JETTON_SWAP_V2_IN_BOC)?;

    let out_cell = TonCell::from_boc_hex(JETTON_SWAP_V2_OUT_FULFILL_BOC)?;
    let fulfill = MoonClmmSwapFulfillV2Msg::from_cell(&out_cell)?;
    assert_eq!(fulfill.query_id, 983_106);
    assert_eq!(fulfill.amount, TLBCoins::new(67_193_921_384));
    assert!(fulfill.swap_params.is_none());
    assert_roundtrip_eq(&fulfill, JETTON_SWAP_V2_OUT_FULFILL_BOC)?;
    Ok(())
}

#[test]
fn test_clmm_v2_jetton_swap_refund_and_refs_mainnet() -> anyhow::Result<()> {
    let refund_cell = TonCell::from_boc_hex(JETTON_SWAP_V2_REFUND_IN_BOC)?;
    let notify = MoonClmmTransferNotificationMsg::from_cell(&refund_cell)?;
    assert_eq!(notify.query_id, 8_726_016);
    assert_eq!(notify.amount, TLBCoins::new(48_059_267));
    let forward = notify
        .forward_payload
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing forward_payload"))?;
    let payload = MoonClmmJettonSwapPayloadV2Msg::from_cell(forward)?;
    assert_eq!(
        payload.swap_params.excess,
        TonAddress::from_str("0:48953dfc6edb28aef1296835ffedfea483926121048f9ce86333923daa277295")?
    );
    assert_eq!(payload.swap_params.sqrt_price_limit, U256::ZERO);
    assert_eq!(payload.swap_params.min_out, TLBCoins::new(67_865_561_747));
    assert!(payload.swap_params.next_fulfill.is_none());
    assert!(payload.swap_params.next_reject.is_none());
    assert_eq!(payload.to_cell()?.to_boc()?, forward.to_boc()?);

    let refs_cell = TonCell::from_boc_hex(JETTON_SWAP_V2_WITH_REFS_IN_BOC)?;
    let notify_refs = MoonClmmTransferNotificationMsg::from_cell(&refs_cell)?;
    assert_eq!(notify_refs.query_id, 460_268_276_966_657);
    assert_eq!(notify_refs.amount, TLBCoins::new(10_538_983));
    let forward_refs = notify_refs
        .forward_payload
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing forward_payload"))?;
    let payload_refs = MoonClmmJettonSwapPayloadV2Msg::from_cell(forward_refs)?;
    assert_eq!(
        payload_refs.swap_params.excess,
        TonAddress::from_str("0:e07a90ca30848a92e149a4ed70b4ca744b0e5534339a0491fb3d02594a8d9c18")?
    );
    assert_eq!(payload_refs.swap_params.sqrt_price_limit, U256::ZERO);
    assert_eq!(payload_refs.swap_params.min_out, TLBCoins::new(14_875_956_355));
    assert!(payload_refs.swap_params.next_fulfill.is_some());
    assert!(payload_refs.swap_params.next_reject.is_some());
    assert_eq!(payload_refs.swap_params.next_fulfill, payload_refs.swap_params.next_reject);
    assert_eq!(payload_refs.to_cell()?.to_boc()?, forward_refs.to_boc()?);
    assert_roundtrip_eq(&notify_refs, JETTON_SWAP_V2_WITH_REFS_IN_BOC)?;
    Ok(())
}

#[test]
fn test_clmm_v2_multihop_fulfill_and_v1_contrast_mainnet() -> anyhow::Result<()> {
    let v2_cell = TonCell::from_boc_hex(MULTIHOP_FULFILL_V2_IN_BOC)?;
    let v2_fulfill = MoonClmmSwapFulfillV2Msg::from_cell(&v2_cell)?;
    assert_eq!(v2_fulfill.query_id, 16_905_987_963_219_972);
    assert_eq!(v2_fulfill.amount, TLBCoins::new(10_881_602_472));
    let v2_params = v2_fulfill
        .swap_params
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing v2 swap_params"))?;
    assert_eq!(v2_params.swap_amount, TLBCoins::new(11_075_414_047));
    assert_eq!(
        v2_params.excess,
        TonAddress::from_str("0:eedc3d405aad9caa22881598e9188cad4d90a87005a681690b879a5c0e78007b")?
    );
    assert_eq!(v2_params.sqrt_price_limit, U256::ZERO);
    assert_eq!(v2_params.min_out, TLBCoins::new(8_391_476));
    assert!(v2_params.next_fulfill.is_some());
    assert!(v2_params.next_reject.is_some());
    assert_roundtrip_eq(&v2_fulfill, MULTIHOP_FULFILL_V2_IN_BOC)?;

    let v1_cell = TonCell::from_boc_hex(MULTIHOP_FULFILL_V1_IN_BOC)?;
    let v1_fulfill = MoonClmmSwapFulfillMsg::from_cell(&v1_cell)?;
    assert_eq!(v1_fulfill.query_id, 1_796_666_478_300);
    assert_eq!(v1_fulfill.amount, TLBCoins::new(24_365_872_038));
    let v1_params = v1_fulfill
        .swap_params
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing v1 swap_params"))?;
    assert_eq!(v1_params.swap_amount, TLBCoins::new(24_089_307_380));
    assert_eq!(
        v1_params.excess,
        TonAddress::from_str("0:a9934a99b1c138e5ca16316efef465cb7114441224214be9b8e0c9a7d87d0606")?
    );
    assert_eq!(
        v1_params.sqrt_price_limit,
        U256::from_str("9472084950353529952285619170777225266")?
    );
    assert!(v1_params.next_fulfill.is_some());
    assert!(v1_params.next_reject.is_some());
    assert_roundtrip_eq(&v1_fulfill, MULTIHOP_FULFILL_V1_IN_BOC)?;

    // Wire distinction: because ordinary TLB decoding tolerates trailing bits/refs, v1 decoders
    // can silently misparse v2 bodies (dropping min_out and corrupting callbacks), so callers
    // must choose v1 vs v2 types explicitly rather than relying on MoonClmmMsg dispatch.
    let v2_native_refund = TonCell::from_boc_hex(NATIVE_TON_SWAP_V2_REFUND_IN_BOC)?;
    let misread_native = MoonClmmSwapMsg::from_cell(&v2_native_refund)?;
    assert!(misread_native.swap_params.next_fulfill.is_none());
    assert!(misread_native.swap_params.next_reject.is_none());
    assert_ne!(misread_native.to_cell()?.to_boc()?, v2_native_refund.to_boc()?);

    let v2_jetton = TonCell::from_boc_hex(JETTON_SWAP_V2_IN_BOC)?;
    let notify = MoonClmmTransferNotificationMsg::from_cell(&v2_jetton)?;
    let forward = notify
        .forward_payload
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing forward_payload"))?;
    assert!(MoonClmmJettonSwapPayloadMsg::from_cell(forward).is_err());

    let v2_jetton_refs = TonCell::from_boc_hex(JETTON_SWAP_V2_WITH_REFS_IN_BOC)?;
    let notify_refs = MoonClmmTransferNotificationMsg::from_cell(&v2_jetton_refs)?;
    let forward_refs = notify_refs
        .forward_payload
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing forward_payload"))?;
    let misread_jetton = MoonClmmJettonSwapPayloadMsg::from_cell(forward_refs)?;
    assert!(misread_jetton.swap_params.next_fulfill.is_none());
    assert!(misread_jetton.swap_params.next_reject.is_some());
    assert_ne!(misread_jetton.to_cell()?.to_boc()?, forward_refs.to_boc()?);

    assert!(MoonClmmSwapFulfillV2Msg::from_cell(&v1_cell).is_err());

    // Independent raw wire checks for MoonClmmJettonSwapFulfillPayloadV2Msg (0x9d142643 + Maybe ^JettonSwapParamsV2).
    let mut empty_fulfill = TonCell::builder();
    empty_fulfill.write_num(&0x9d142643u32, 32)?;
    empty_fulfill.write_bit(false)?;
    let empty_fulfill_cell = empty_fulfill.build()?;
    let decoded_empty = MoonClmmJettonSwapFulfillPayloadV2Msg::from_cell(&empty_fulfill_cell)?;
    assert!(decoded_empty.swap_params.is_none());
    assert_eq!(decoded_empty.to_cell()?.to_boc()?, empty_fulfill_cell.to_boc()?);

    // Build a raw JettonSwapParamsV2 ref by stripping the 32-bit 0xd151210f opcode from the mainnet forward_payload.
    let mut fwd_parser = forward.parser();
    assert_eq!(fwd_parser.read_num::<u32>(32)?, 0xd151210f);
    let params_bits_len = forward.data_len_bits() - 32;
    let params_bytes = fwd_parser.read_bits(params_bits_len)?;
    let mut raw_params = TonCell::builder();
    raw_params.write_bits(&params_bytes, params_bits_len)?;
    let mut raw_fulfill = TonCell::builder();
    raw_fulfill.write_num(&0x9d142643u32, 32)?;
    raw_fulfill.write_bit(true)?;
    raw_fulfill.write_ref(raw_params.build()?)?;
    let raw_fulfill_cell = raw_fulfill.build()?;
    let decoded_fulfill = MoonClmmJettonSwapFulfillPayloadV2Msg::from_cell(&raw_fulfill_cell)?;
    let decoded_params = decoded_fulfill
        .swap_params
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing jetton fulfill v2 swap_params"))?;
    assert_eq!(
        decoded_params.excess,
        TonAddress::from_str("0:b63aa2f776e1424c97bd49d5af5258a88eeeb68e57d73a464f05c8e07d66c3e4")?
    );
    assert_eq!(
        decoded_params.sqrt_price_limit,
        U256::from_str("9086716973807609110672549708895303479")?
    );
    assert_eq!(decoded_params.min_out, TLBCoins::new(67_169_594_102));
    assert!(decoded_params.next_fulfill.is_none());
    assert!(decoded_params.next_reject.is_none());
    assert_eq!(decoded_fulfill.to_cell()?.to_boc()?, raw_fulfill_cell.to_boc()?);
    Ok(())
}
