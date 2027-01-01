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
const PRODUCT_LIST_SUCCESS_CODE: u32 = 0;
const REGION_LOCK_RESPONSE_CODE: u32 = 3;

#[derive(Debug)]
pub struct StoreProductListResponse {
    pub result_code: u32,
    pub currency_id: i32,
    pub catalog: StoreCatalogInput,
}

#[derive(Debug)]
pub struct StorePurchaseListResponse {
    pub result_code: u32,
    pub rows: Vec<StorePurchaseInput>,
}

pub fn apply_product_list_response(
    store: &mut StoreSecureState,
    mut response: StoreProductListResponse,
) {
    store.last_product_list_response_error = response.result_code;
    store.region_locked = response.result_code == REGION_LOCK_RESPONSE_CODE;
    if response.result_code != PRODUCT_LIST_SUCCESS_CODE {
        store.catalog.groups.clear();
        store.catalog.products.clear();
        store.has_product_list = false;
        return;
    }
    response.catalog.groups.sort_by_key(|group| group.order);
    response
        .catalog
        .entries
        .sort_by_key(|entry| (entry.group_id, entry.order));
    store.catalog = response.catalog;
    store.currency_id = response.currency_id;
    store.derived_region = None;
    store.last_product_list_response_error = 0;
    store.region_locked = false;
    store.has_product_list = true;
}

pub fn apply_purchase_list_response(
    store: &mut StoreSecureState,
    response: StorePurchaseListResponse,
) {
    store.has_purchase_list = response.result_code == PRODUCT_LIST_SUCCESS_CODE;
    store.purchase_list = if store.has_purchase_list {
        response.rows
    } else {
        Vec::new()
    };
}

pub fn queue_purchase_list_notification(store: &mut super::store_glue_model::StoreGlueState) {
    if !store.callbacks.store_purchase_list_updated {
        return;
    }
    if store.store_secure.purchase_list_notification_pending {
        return;
    }
    store.store_secure.purchase_list_notification_pending = true;
}
