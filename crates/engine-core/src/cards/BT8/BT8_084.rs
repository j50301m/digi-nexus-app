//! BT8-084 Kimeramon（キメラモン） — White Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Composite], Data.
//! Digivolve: Multicolor Lv.4: Cost 4.
//! Special Digivolution Condition: [DNA Digivolve] 0 from Lv.4 + Lv.4 (any colour).
//!   Digivolve unsuspended with the 2 specified Digimon stacked on top of each other.
//! Effect: [When Digivolving] You may place 1 level 5 or lower Digimon card from your trash under
//!         this Digimon as its bottom digivolution card. Then, up to 4 of your opponent's Digimon
//!         get -1000 DP for each of this Digimon's colors until the end of your opponent's next turn.
//!         [Your Turn] This Digimon is treated as also having the colors of its digivolution cards.
//!         While this Digimon has 4 or more colors, it gets +4000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_084::DP_DOWN_PICK;
use crate::decision::prompt::catalog::bt8_084::PLACE_PICK;

/// "a level 5 or lower Digimon card" — the trash-placement candidate.
fn digimon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 5)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // (a) "you may place 1 Lv.≤5 Digimon card from your trash under this as the bottom digivolution
    // card" — labeled yes/no gate, then the mandatory pick (decision-UX rule). No candidate ⇒ skip.
    let trash_cands: Vec<usize> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(digimon_le5))
        .map(|(i, _)| i)
        .collect();
    if !trash_cands.is_empty() {
        // Present only the Lv.≤5 Digimon cards (by id) and map the choice back to a trash index.
        let opts: Vec<CardId> = trash_cands
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        let picked = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?;
        if let Some(&sel) = picked.first()
            && let Some(&trash_idx) = trash_cands.get(sel)
        {
            ops.push(Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: ctx.controller,
                host: me.clone(),
                indices: vec![trash_idx],
                below_top: false, // §4-4-2 default: the BOTTOM digivolution card
            });
        }
    }
    if ops.is_empty() {
        debuff_per_color(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            debuff_per_color(ctx, me)
        }))
    }
}

fn debuff_per_color(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    let colors = ctx.game.effective_colors(ctx.registry, &me);
    let delta = -1000 * colors.len() as i32;
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 4, &DP_DOWN_PICK)?;
    if delta != 0 {
        ops.extend(
            Simultaneous::ModifyDp {
                targets,
                delta,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}
// [Your Turn] "while this Digimon has 4 or more colors, +4000 DP" — the CURRENT colour count
// through the sanctioned in-fold read (the old printed-stack count was a legacy
// recursion workaround that a future external AddColor source would have silently missed).
fn plus_4000_if_4_colors_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid
        .clone()
        .as_ref()
        .map_or_else(Vec::new, |iid| pctx.effective_colors(iid))
        .len()
        >= 4
}

pub static CARD: CardDef = CardDef {
    number: "BT8-084",
    name: "キメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        // "Multicolor Lv.4: Cost 4" — a Lv.4 source of ANY colour (no colour restriction).
        colors: &[],
        level: Some(4),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    // [DNA Digivolve] 0 from Lv.4 + Lv.4 (any colour): both slots colourless, level 4.
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: None,
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::COMPOSITE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may place 1 level 5 or lower Digimon card from your trash under this Digimon as its bottom digivolution card. Then, up to 4 of your opponent's Digimon get -1000 DP for each of this Digimon's colors until the end of your opponent's next turn.",
            "【進化時】自分のトラッシュから、Lv.5以下のデジモンカード1枚をこのデジモンの進化元の1番下に置ける。その後、次の相手のターン終了時まで、相手のデジモン4体までを、このデジモンの色1色ごとにDP-1000。",
            "【進化時】從我方廢卡區中，可以將1張Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元最下面。之後，在下一個對方回合結束前，此數碼寶貝每有1種顏色，對方至多4隻數碼寶貝的DP值-1000。",
            "【进化时】可以从我方的废弃区中，将1张等级不高于Lv.5的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，直到下个对方的回合结束时为止，此数码宝贝的颜色每有1种，对方最多4只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DigivolutionColors,
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: plus_4000_if_4_colors_condition,
                grants: &[Modifier::Dp(4000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &RED4, &GREEN4, &BLUE3, &OPP, &FILLER])
    }

    // The DNA req accepts any Lv.4 + Lv.4 (colourless slots).
    #[test]
    fn dna_req_is_two_colourless_lv4_slots() {
        assert_eq!(CARD.dna.len(), 1);
        assert!(CARD.dna[0].left.color.is_none() && CARD.dna[0].left.level == Some(4));
        assert!(CARD.dna[0].right.color.is_none() && CARD.dna[0].right.level == Some(4));
        assert_eq!(CARD.dna[0].cost, 0);
    }

    // [Your Turn] AddColor: Kimeramon (white) over a red + a green under-card is treated as
    // white/red/green on its own turn (3 colours) — but NOT on the opponent's turn ([Your Turn] gate).
    #[test]
    fn treated_as_under_card_colours_on_your_turn_only() {
        let reg = reg();
        let mut g = Game::new();
        g.next_iid = 50;
        // stack bottom→top: Red4 (under), Green4 (under), Kimeramon (top).
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-G4", "BT8-084"]));
        g.turn = 0; // Kimeramon's controller's turn → [Your Turn] live
        let cols = crate::effective_colors(&g, &reg, 1);
        assert!(cols.contains(&Color::White), "printed white");
        assert!(cols.contains(&Color::Red), "red under-card colour");
        assert!(cols.contains(&Color::Green), "green under-card colour");
        assert_eq!(cols.len(), 3, "white/red/green = 3 colours (Q1763)");
        // Opponent's turn: the [Your Turn] grant is off → white only.
        g.turn = 1;
        let cols_opp = crate::effective_colors(&g, &reg, 1);
        assert_eq!(
            cols_opp,
            vec![Color::White],
            "white only on the opponent's turn"
        );
    }

    // [Your Turn] +4000 when ≥4 colours: white + red + green + blue under-cards = 4 colours → +4000.
    // CRITICAL: this read must NOT stack-overflow (the recursion class). 8000 + 4000 = 12000.
    #[test]
    fn plus_4000_when_four_or_more_colours_no_recursion() {
        let reg = reg();
        let mut g = Game::new();
        g.next_iid = 50;
        // under-cards red + green + blue, top white Kimeramon = 4 distinct colours.
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-G4", "T-B3", "BT8-084"]));
        g.turn = 0;
        // effective colour count is 4 (white/red/green/blue).
        assert_eq!(crate::effective_colors(&g, &reg, 1).len(), 4);
        // The +4000 lands (and computing effective DP does not overflow).
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "8000 + 4000 (≥4 colours)"
        );
        // Only 3 colours (drop the blue) → no +4000.
        g.players[0].battle.clear();
        g.players[0]
            .battle
            .push(inst(2, &["T-R4", "T-G4", "BT8-084"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            8000,
            "3 colours → no +4000"
        );
    }

    // Regression: "while this Digimon has 4 or more colors" counts its CURRENT colours —
    // an EXTERNAL colour grant (§2-2 gained colour, Q1728: an `AddColor` buff from another
    // effect) is a fourth colour beside white/red/green → +4000. (The old printed-stack count saw
    // 3 and withheld it.)
    #[test]
    fn plus_4000_when_the_fourth_colour_is_an_external_grant() {
        let reg = reg();
        let mut g = Game::new();
        g.next_iid = 50;
        let mut kim = inst(1, &["T-R4", "T-G4", "BT8-084"]); // white/red/green printed
        kim.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(kim);
        g.turn = 0;
        assert_eq!(crate::effective_colors(&g, &reg, 1).len(), 4);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "8000 + 4000: the granted blue is the fourth colour NOW"
        );
    }

    // +4000 is [Your Turn]-gated: on the opponent's turn the colour treatment AND the +4000 lapse.
    #[test]
    fn plus_4000_off_on_opponents_turn() {
        let reg = reg();
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-G4", "T-B3", "BT8-084"]));
        g.turn = 1; // opponent's turn
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "white only, no +4000"
        );
    }

    // [When Digivolving]: DNA-digivolve Red4 + Green4 into Kimeramon; place a Lv.≤5 Digimon from
    // trash under it, then give an opponent Digimon -1000 × colour-count DP. After placing a blue
    // under-card, Kimeramon is white/red/green/blue = 4 colours → opponent gets -4000.
    #[test]
    fn when_digivolving_places_under_and_multiplies_dp_down() {
        for place in [true, false] {
            let reg = reg();
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 5;
            g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
            g.players[0].battle.push(inst(1, &["T-R4"])); // DNA source A (red Lv.4)
            g.players[0].battle.push(inst(2, &["T-G4"])); // DNA source B (green Lv.4)
            g.players[0].hand = vec!["BT8-084".into()];
            g.players[0].trash = vec!["T-B3".into()]; // a blue Lv.3 to place under
            g.players[1].battle.push(inst(10, &["T-OPP"])); // an opponent Digimon (DP 6000)
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            });
            // Drive: yes (place) → pick the blue card (index 0) → pick the opponent Digimon (iid 10).
            let mut decision_steps = 0;
            while r == StepResult::AwaitDecision {
                decision_steps += 1;
                assert!(decision_steps <= 32, "decision loop did not advance");
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::OrderCards { selected, .. } => {
                        e.answer_choice(Answer::Indices(selected))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(place))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if place { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { .. } => {
                        assert_eq!(
                            e.game().players[0].trash.is_empty(),
                            place,
                            "actual placement precedes DP selection"
                        );
                        assert_eq!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.stack().contains(&BLUE3.number.to_string())),
                            place
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            // The merged Kimeramon now has red, green (sources) + blue (placed) under it = white/red/
            // green/blue, 4 colours.
            let k = c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("BT8-084"))
                .expect("Kimeramon on the field");
            assert_eq!(
                k.stack().iter().any(|x| x == "T-B3"),
                place,
                "the blue card was placed under"
            );
            assert_eq!(
                crate::effective_colors(c, &reg, k.iid).len(),
                if place { 4 } else { 3 },
                "actual colors after optional placement"
            );
            // The opponent's 6000-DP Digimon got -4000 (= -1000 × 4 colours) → effective 2000.
            assert_eq!(
                crate::effective_dp(c, &reg, 10),
                if place { 2000 } else { 3000 },
                "fresh color count also applies after declining placement"
            );
        }
    }
}
