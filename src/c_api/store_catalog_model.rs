//! Host-supplied inputs for the C_StoreSecure catalog and list surface.
use super::c_store_glue;
use crate::lua_api::WowLuaEnv;
use rilua::Val;
pub use sim_base::c_api::store_catalog_model::StoreCatalogInput;
pub use sim_base::c_api::store_catalog_model::StoreCurrencyInfo;
pub use sim_base::c_api::store_catalog_model::StoreEntryInput;
pub use sim_base::c_api::store_catalog_model::StoreProductCardInput;
pub use sim_base::c_api::store_catalog_model::StoreProductDeliverableInput;
pub use sim_base::c_api::store_catalog_model::StoreProductGroupInput;
pub use sim_base::c_api::store_catalog_model::StoreProductInput;
pub use sim_base::c_api::store_catalog_model::StoreProductSharedData;
pub use sim_base::c_api::store_catalog_model::StorePurchaseInput;
pub use sim_base::c_api::store_catalog_model::StoreSecureState;
pub use sim_social::c_api::store_catalog_model::StoreProductListResponse;
pub use sim_social::c_api::store_catalog_model::StorePurchaseListResponse;
use sim_social::c_api::store_catalog_model::apply_product_list_response;
use sim_social::c_api::store_catalog_model::apply_purchase_list_response;
use sim_social::c_api::store_catalog_model::queue_purchase_list_notification;

pub fn receive_disconnect(env: &WowLuaEnv) {
    if !c_store_glue::enabled() {
        return;
    }
    let mut sim = env.state().borrow_mut();
    let store = &mut sim.store_glue.store_secure;
    store.available = false;
    store.has_product_list = false;
    store.has_purchase_list = false;
    store.region_locked = false;
    store.last_product_list_response_error = 0;
    store.currency_id = 0;
    store.dynamic_prices.clear();
    sim.store_glue.connection_present = false;
}

pub fn receive_availability(env: &WowLuaEnv, available: bool) -> crate::Result<()> {
    if !c_store_glue::enabled() {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        sim.store_glue.store_secure.available = available;
        sim.store_glue.callbacks.store_status_changed
    };
    if notify {
        env.fire_event_with_args("STORE_STATUS_CHANGED", &[])?;
    }
    Ok(())
}

pub fn receive_product_list(
    env: &WowLuaEnv,
    response: StoreProductListResponse,
) -> crate::Result<()> {
    if !c_store_glue::enabled() {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        apply_product_list_response(&mut sim.store_glue.store_secure, response);
        sim.store_glue.callbacks.store_products_updated
    };
    if notify {
        env.fire_event_with_args("STORE_PRODUCTS_UPDATED", &[])?;
    }
    Ok(())
}

pub fn receive_purchase_list(
    env: &WowLuaEnv,
    response: StorePurchaseListResponse,
) -> crate::Result<()> {
    if !c_store_glue::enabled() {
        return Ok(());
    }
    {
        let mut sim = env.state().borrow_mut();
        apply_purchase_list_response(&mut sim.store_glue.store_secure, response);
        queue_purchase_list_notification(&mut sim.store_glue);
    }
    Ok(())
}

pub fn flush_purchase_list_notification(env: &WowLuaEnv) -> crate::Result<()> {
    if !c_store_glue::enabled() {
        return Ok(());
    }
    let pending = {
        let mut sim = env.state().borrow_mut();
        std::mem::take(
            &mut sim
                .store_glue
                .store_secure
                .purchase_list_notification_pending,
        )
    };
    if pending {
        env.fire_event_with_args("STORE_PURCHASE_LIST_UPDATED", &[])?;
    }
    Ok(())
}

pub fn receive_dynamic_price(env: &WowLuaEnv, product_id: i32, data: Vec<u8>) -> crate::Result<()> {
    if !c_store_glue::enabled() {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        sim.store_glue
            .store_secure
            .dynamic_prices
            .insert(product_id, data);
        sim.store_glue.callbacks.dynamic_bundle_price_updated
    };
    if notify {
        env.fire_event_with_args(
            "DYNAMIC_BUNDLE_PRICE_UPDATED",
            &[Val::Num(f64::from(product_id))],
        )?;
    }
    Ok(())
}
