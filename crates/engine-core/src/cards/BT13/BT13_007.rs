//! BT13-007 King Drasil_7D6（イグドラシル_7D6） — Digi-Egg / White / **Lv. -** (the name row prints a dash, not a
//!   number) / Form Mega / Attribute Unknown / Digi-Type [9000]. It prints NO DP: the `9000` sits
//!   in the Digi-Type slot of the `Mega | Unknown | 9000` row, which is where a Digimon prints its
//!   type, not its DP (the DP box is the top-right corner and this card has none).
//! Traits: 9000. NOT [Royal Knight] — every [Royal Knight] on this card is a reference to OTHER
//!   cards' trait, which is what the printed text gates on.
//! [Effect]
//!   [Breeding][Your Turn] All of your Digimon can't digivolve.
//!   [Breeding][Your Turn][Once Per Turn] When a [Royal Knight] trait Digimon card would be played,
//!     you may reduce the play cost by 4. Further reduce it by 1 for each of this Digimon's
//!     digivolution cards.
//!   [Breeding][Start of Your Main Phase] Reveal the top card of your Digi-Egg deck, then place that
//!     card and all of your [Royal Knight] trait Digimon as this Digimon's bottom digivolution cards.
//! [Inherited Effect]
//!   [Breeding][Your Turn][Once Per Turn] When an Option card with the [Royal Knight] trait is placed
//!     in the battle area, gain 1 memory.
//! [Security] (none)
//! Q&A: Q2259 box1 blocks DNA / burst / app-fusion / spirit digivolves too. Q2260 it blocks the
//!   "treat your Tamer as a Lv.3" spirit digivolve. Q2261 a PRINTED digivolve-FROM-Tamer line stays
//!   legal. Q2262 box2's reduction = 4 + (this Digimon's digivolution-card count). Q2263 box3 is
//!   mandatory-as-possible (you must do as much as you can). Q2264 the activating player orders the
//!   placed bottom dv-cards. Q2265 a card PLACED under from the egg deck is NOT "processed".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_007::REDUCE_GATE;

/// "a [Royal Knight] trait Digimon card" being played BY YOU (the would-be-played card identity).
fn would_be_played_royal_knight(ctx: &Ctx) -> bool {
    own_play_matches(ctx, None, |d| {
        d.is_digimon_card() && crate::card_query::catalog::bt13_007::TRAIT_EXACT_1.matches(&d)
    })
}

/// box2 [Breeding][Your Turn][OPT]: a [Royal Knight] Digimon you play may have its cost reduced by
/// 4 + this King Drasil's digivolution-card count (Q2262).
fn would_be_played_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller || !would_be_played_royal_knight(ctx) {
        return Ok(Outcome::Nothing); // [Your Turn] + the RK gate
    }
    if !ctx.activation_gate(&REDUCE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // "Further reduce it by 1 for each of this Digimon's digivolution cards" — read the breeding King
    // instance's stack (dv-cards = everything below its top).
    let dv = ctx
        .self_iid
        .clone()
        .and_then(|me| crate::find_field_instance(ctx.game, me))
        .and_then(|(p, zone, ix)| match zone {
            crate::FieldZone::Breeding => ctx.game.breeding(p).nth(ix),
            crate::FieldZone::Battle => ctx.game.battle(p).nth(ix),
        })
        .map_or(0, |inst| inst.digivolution_len());
    let reduce = 4u32.saturating_add(dv as u32);
    Ok(Outcome::replace(Replace::ReducePlayCost(reduce as i32)))
}

/// box3 [Breeding][Start of Your Main Phase]: reveal the egg-deck top + place it AND all your [Royal
/// Knight] Digimon under this King Drasil as bottom dv-cards (Q2263 mandatory-as-possible).
fn start_of_main_place_under(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let rk_field: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon() && crate::card_query::catalog::bt13_007::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|inst| inst.iid())
        .collect();
    let cards = std::iter::once(UnderCardPlacement::EggDeckTop {
        player: ctx.controller,
    })
    .chain(
        rk_field
            .into_iter()
            .map(|iid| UnderCardPlacement::Field { iid }),
    )
    .collect();
    Ok(Outcome::Sequence(
        Simultaneous::PlaceCardsUnder {
            order: PlacementOrder::Choose,
            host: me,
            cards,
        }
        .into_ops(),
    ))
}

/// inherited [Breeding][Your Turn][OPT]: a [Royal Knight] Option placed in the battle area → +1 memory
/// (A4 `When::OptionPlacedInBattle` broadcast; live while the egg sits in breeding).
fn rk_option_placed_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionPlacedInBattle { iid, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller {
        return Ok(Outcome::Nothing); // your Option
    }
    let is_rk = crate::find_instance(ctx.game, iid)
        .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
        .and_then(|inst| top_card_def(ctx.game, ctx.registry, inst.iid()))
        .is_some_and(|d| crate::card_query::catalog::bt13_007::TRAIT_EXACT_1.matches(&d));
    if !is_rk {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-007",
    name: "イグドラシル_7D6",
    card_type: CardType::DigiEgg,
    attribute: Attribute::Unknown,
    colors: &[Color::White],
    form: Form::Mega,
    traits: &[crate::TypeTrait::TYPE_9000],
    // Printed `[Effect]` boxes (the three below plus this rule): live only off the breeding
    // stack's TOP card (§4-3-3). Only the last box is printed in the `[Inherited]` section.
    rules: &[RuleEffect {
        active_at: ActiveAt::BreedingTop,
        turn: TurnScope::YourTurn,
        lock: RuleLock::OwnDigivolveWhileBreeding,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Breeding][Start of Your Main Phase]",
                "［育成］【自分のメインフェイズ開始時】",
                "［育成］【我方主要階段開始時】",
                "[养成]【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Breeding][Start of Your Main Phase] Reveal the top card of your Digi-Egg deck, then place that card and all of your [Royal Knight] trait Digimon as this Digimon's bottom digivolution cards.",
                "［育成］【自分のメインフェイズ開始時】自分のデジタマデッキの上から1枚をオープンし、そのカードと特徴に「ロイヤルナイツ」を持つ自分のデジモン全てをこのデジモンの進化元の下に置く。",
                "［育成］【我方主要階段開始時】從我方數碼蛋卡組最上面翻開1張卡片，將該張卡片和我方擁有「皇家騎士」特徵的數碼寶貝全數放置在此數碼寶貝的進化元下面。",
                "[养成]【我方的主要阶段开始时】翻开我方数码蛋卡组最上方的1张卡牌，并将该卡牌和我方场上所有拥有“皇家骑士”特征的数码宝贝置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Breeding][Your Turn][Once Per Turn]",
                "［育成］【自分のターン】[ターンに1回]",
                "［育成］【我方回合】［每回合1次］",
                "[养成]【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Breeding][Your Turn][Once Per Turn] When a [Royal Knight] trait Digimon card would be played, you may reduce the play cost by 4. Further reduce it by 1 for each of this Digimon's digivolution cards.",
                "［育成］【自分のターン】[ターンに1回]特徴に「ロイヤルナイツ」を持つデジモンカードを登場させるとき、支払う登場コスト-4できる。このデジモンの進化元1枚ごとにこのコスト軽減効果の数値-1。",
                "［育成］【我方回合】［每回合1次］使擁有「皇家騎士」特徵的數碼寶貝卡登場時，即可耗費登場消耗值-4。此數碼寶貝每有1張進化元卡此消耗值減輕效果的數值-1。",
                "[养成]【我方的回合】[每回合1次]当拥有“皇家骑士”特征的数码宝贝卡牌将要登场时，需支付的登场费用可以-4。此数码宝贝每持有1张进化源，此费用减少效果的数值-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r2",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Breeding][Your Turn][Once Per Turn]",
                "{育成}【自分のターン】[ターンに1回]",
                "［育成］【我方回合】［每回合1次］",
                "[养成]【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Breeding][Your Turn][Once Per Turn] When an Option card with the [Royal Knight] trait is placed in the battle area, gain 1 memory.",
                "{育成}【自分のターン】[ターンに1回]特徴に「ロイヤルナイツ」を持つオプションカードがバトルエリアに置かれたとき、メモリー+1。",
                "［育成］【我方回合】［每回合1次］放置擁有「皇家騎士」特徵的行動卡在戰鬥區時，記憶體+1。",
                "[养成]【我方的回合】[每回合1次]当拥有“皇家骑士”特征的选项卡牌置于战斗区时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_place_under(ctx),
            },
        ),
        Effect::new(
            When::OptionPlacedInBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| rk_option_placed_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The printed card, read off `.../cardlist/card/BT13-007.png`: the name row is
    /// `Lv. -  King Drasil_7D6`, and the row under the name is `Mega | Unknown | 9000` —
    /// Form | Attribute | Digi-Type, which is where a Digimon prints its TYPE. So this card has
    /// no level, no DP (the DP box is the top-right corner and this card has none), and its one
    /// Digi-Type is `9000`. It had carried `Lv.2` and a `[Royal Knight]` trait it does not print:
    /// every `[Royal Knight]` in its text is a reference to OTHER cards, which is what the
    /// printed effects gate on.
    #[test]
    fn the_king_prints_no_level_no_dp_and_the_digi_type_9000() {
        assert!(!(CARD.level).exists());
        assert!(!(CARD.dp).exists());
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["9000型"],
            "the Digi-Type slot reads 9000 — the card is not itself a [Royal Knight]"
        );
    }

    static RK_FIELD: CardDef = CardDef {
        number: "T-RKF",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static RK_HAND: CardDef = CardDef {
        number: "T-RKH",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    /// The Lv.3 hatched over the King. §4-3-3: its `[Inherited]` box is live only while the King
    /// is a DIGIVOLUTION card, so every inherited-box test buries it under this.
    static HATCHED: CardDef = CardDef {
        number: "T-HATCH",
        name: "Hatchmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // box1 (A3): King Drasil in breeding locks the controller's standard digivolve.
    #[test]
    fn box1_blocks_own_digivolve_while_breeding() {
        static LV3: CardDef = CardDef {
            number: "T-L3",
            name: "L3",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static LV4: CardDef = CardDef {
            number: "T-L4",
            name: "L4",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::White],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["BT13-007"]));
        g.players[0].battle.push(inst(10, &["T-L3"]));
        g.players[0].hand = vec!["T-L4".into()];
        assert!(
            !crate::sim::Reader::new(&g, &reg).can_digivolve(0, 0, 10),
            "King Drasil in breeding blocks the digivolve"
        );
        // Submit the digivolve for real, not just ask whether it is legal: the memory and the board
        // are what a player would see, and a predicate that agrees with itself proves neither.
        let mut e = Engine::new(g.clone(), &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 10,
        });
        assert_eq!(r, StepResult::Idle, "blocked digivolve is a silent no-op");
        let c = e.committed();
        assert_eq!(c.memory, g.memory, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-L4"),
            "the hand card stayed put"
        );
        g.players[0].breeding.clear();
        assert!(
            crate::sim::Reader::new(&g, &reg).can_digivolve(0, 0, 10),
            "lock lifts without the king"
        );
        // …and once lifted it really completes, so the block above was the lock and not a broken board.
        let mut e2 = Engine::new(g.clone(), &reg);
        act_scripted(
            &mut e2,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 10,
            },
            &[],
        );
        assert_eq!(
            e2.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-L4"),
            "without the king the same digivolve completes"
        );
    }

    // box3 (GG1): at Start of Main, reveal the egg-deck top + place it AND all field RKs under King.
    #[test]
    fn box3_places_egg_top_and_field_rk_under_king() {
        let reg = Registry::new(vec![&CARD, &RK_FIELD, &EGG]);
        let mut g = base();
        g.phase = Phase::Draw; // start before Main so advancing reaches Start of Main
        g.players[0].deck = vec!["T-EGG".into(); 5]; // §turn draw fodder
        g.players[0].breeding.push(inst(1, &["BT13-007"])); // the breeding King (breeding occupied)
        g.players[0].battle.push(inst(10, &["T-RKF"])); // a field [Royal Knight]
        g.players[0].egg_deck = vec!["T-EGG".into()]; // top of egg deck = tail
        let mut e = Engine::new(g, &reg);
        // Draw → Breeding, then Breeding → Main (the lone "nothing" auto-resolves) fires Start-of-Main.
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::AdvancePhase),
            StepResult::Idle
        ); // Draw → Breeding
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::AdvancePhase); // Breeding → Main → Start-of-Main box
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                Some(DecisionKind::YesNo) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false))
                }
                Some(DecisionKind::ChooseMode { .. }) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        let king = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 1)
            .expect("king still in breeding");
        // The egg-deck top + the field RK are now under the King (below its top).
        assert!(
            king.stack().contains(&"T-EGG".to_string()),
            "the revealed egg was placed under the King"
        );
        assert!(
            king.stack().contains(&"T-RKF".to_string()),
            "the field [Royal Knight] was placed under the King"
        );
        assert_eq!(
            king.stack_top().map(String::as_str),
            Some("BT13-007"),
            "King is still the top"
        );
        assert!(
            c.players[0].egg_deck.is_empty(),
            "the egg-deck top was consumed"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "the field RK left the battle area"
        );
    }

    // box2 (Q2262): a [Royal Knight] Digimon you play has its cost reduced by 4 + the King's dv-count.
    #[test]
    fn box2_reduces_royal_knight_play_cost_by_4_plus_dv() {
        let reg = Registry::new(vec![&CARD, &RK_HAND, &EGG]);
        let mut g = base();
        g.memory = 10;
        // King with ONE dv-card (an egg under it) → reduction = 4 + 1 = 5.
        g.players[0].breeding.push(inst(1, &["T-EGG", "BT13-007"]));
        g.players[0].hand = vec!["T-RKH".into()]; // a [Royal Knight] Lv.6, play cost 13
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the cost-reduction gate was offered for the RK play"
        );
        let c = e.committed();
        // cost 13 − 5 = 8 paid: memory 10 → 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "play cost reduced by 4 + 1 dv-card (13 → 8; 10 → 2)"
        );
    }

    // inherited (A4): a [Royal Knight] Option placed in battle while King is in breeding → +1 memory.
    #[test]
    fn inherited_rk_option_placed_gains_memory() {
        static RK_OPT: CardDef = CardDef {
            number: "T-RKOPT",
            name: "RkOpt",
            card_type: CardType::Option,
            colors: &[Color::White],
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::ROYAL_KNIGHT],
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceThisOptionInBattle,
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HATCHED, &RK_OPT]);
        let mut g = base();
        g.memory = 0;
        // The King is a DIGIVOLUTION card of the breeding Digimon — where an inherited box lives.
        g.players[0]
            .breeding
            .push(inst(1, &["BT13-007", "T-HATCH"]));
        g.players[0].hand = vec!["T-RKOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-RKOPT".to_string()]),
            "the RK Option entered the battle area"
        );
        assert_eq!(c.memory, 1, "King's inherited box gained 1 memory");
    }

    // §4-3-3 / glossary "Inherited Effect: active only as a digivolution card": an un-hatched King
    // sitting alone in the breeding area is the Digimon, not one of its digivolution cards, so it
    // supplies no inherited box at all.
    // REVERT-PROOF: read `ActiveAt::Breeding` as live from any breeding position and this gains 1.
    #[test]
    fn the_inherited_box_is_off_while_the_king_is_the_breeding_top() {
        static RK_OPT: CardDef = CardDef {
            number: "T-RKOPT",
            name: "RkOpt",
            card_type: CardType::Option,
            colors: &[Color::White],
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::ROYAL_KNIGHT],
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceThisOptionInBattle,
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RK_OPT]);
        let mut g = base();
        g.memory = 0;
        g.players[0].breeding.push(inst(1, &["BT13-007"])); // nothing hatched over it
        g.players[0].hand = vec!["T-RKOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-RKOPT".to_string()]),
            "the RK Option still entered the battle area"
        );
        assert_eq!(
            c.memory, 0,
            "no inherited box from the stack's own top card"
        );
    }
}
