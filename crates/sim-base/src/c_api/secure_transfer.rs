#[derive(Clone, Debug, Default)]
pub struct SecureTransferInputs {
    pub should_show_trade_offer_warning: bool,
    pub housing_purchase_cost: Option<f64>,
    pub housing_purchase_quantity: Option<f64>,
    pub housing_vc_purchase_product_id: Option<f64>,
    /// PTR: the product of a virtual-currency purchase confirmation.
    pub vc_purchase_product_id: Option<f64>,
}
