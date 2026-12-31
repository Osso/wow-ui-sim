use super::{open_env, run};

/// Two nodes: the current one and one reachable for 40 copper.
const OPEN_TAXI: &str = r#"
    local function node(index, name, state, x, cost, routes)
        return { mapID = 1463, nodeID = 900 + index, name = name, atlasName = "TaxiNode",
            textureKit = "", faction = 0, x = x, y = 0.5, state = state, slotIndex = index,
            isUndiscovered = false, useSpecialIcon = false, isMapLayerTransition = false,
            cost = cost, routes = routes }
    end
    A_Admin.SetTaxiMapNodes({
        node(1, "Stormwind", 0, 0.3),
        node(2, "Ironforge", 1, 0.6, 40, { { sourceSlot = 1, destinationSlot = 2 } }),
    })
    A_Admin.SetTaxiMapID(1463)
    A_Admin.OpenTaxiMap(1)
"#;

#[test]
fn taxi_map_shows_nodes_and_charges_the_flight() {
    let env = open_env();
    run(&env, "A_Admin.SetMoney(100)");
    run(&env, OPEN_TAXI);
    run(
        &env,
        r#"
        assert(TaxiFrame:IsVisible(), "taxi map")
        assert(TaxiMap:GetTexture():upper():match("TAXIMAP0$"), TaxiMap:GetTexture())
        assert(NumTaxiNodes() == 2 and TaxiButton2:IsVisible())
        assert(TaxiNodeName(2) == "Ironforge" and TaxiNodeCost(2) == 40)
        TaxiButton2:Click()
        "#,
    );
    env.process_timers().expect("taxi departure");
    run(
        &env,
        r#"
        assert(GetMoney() == 60, GetMoney())
        assert(UnitOnTaxi("player"), "not in flight")
        assert(not TaxiFrame:IsVisible(), "taxi map stays open")
        "#,
    );
}
