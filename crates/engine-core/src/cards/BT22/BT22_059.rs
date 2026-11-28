//! BT22-059 Infermon（インフェルモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Unknown /
//!   [Unidentified][CS].
//! Digivolve: Black Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 5 or less.
//!     Then, if you have [Arata Sanada] or [Eater Adam], your opponent's effects can't reduce this
//!     Digimon's DP or return it to hands or decks until their turn ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your Digimon with the [Unidentified] trait are deleted,
//!     you may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/
//!     Unknown/Unidentified/3000 DP)
//! [Security] (none)
//! (no official Q&A)

use crate::card_query::catalog::bt22_059 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_059::DELETE_PICK;
use crate::decision::prompt::catalog::bt22_059::PLAY_DIABOROMON_GATE;

/// Whether the controller has a field card named [Arata Sanada] or [Eater Adam] (bare-bracket = name-is).
fn controls_arata_or_eater_adam(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::NAME_EXACT_ARATA_SANADA) || d.matches_name(&query::NAME_EXACT_2)
    })
}

/// `[On Play]/[When Digivolving]`: delete a ≤5-cost opponent Digimon; then conditionally grant self
/// the DP-reduction / return immunities until the opponent's turn ends.
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 ... with a play cost of 5 or less" — mandatory; forced pick if a candidate exists.
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: target });
    }
    if ops.is_empty() {
        grant_immunities(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            grant_immunities(ctx, me)
        }))
    }
}

fn grant_immunities(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if you have [Arata Sanada] or [Eater Adam], your opponent's effects can't reduce this
    // Digimon's DP or return it to hands or decks until their turn ends."
    if controls_arata_or_eater_adam(ctx) {
        // 「相手のターン終了まで」 reads the live turn: fired on the opponent's turn it expires at
        // the end of THAT turn, not a whole turn later.
        let duration = until_their_turn_end(ctx);
        ops.push(Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: duration.clone(),
        });
        ops.push(Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::ReturnByOpponentEffects,
            duration,
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// inherited `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when one of your [Unidentified]
/// Digimon is deleted, you MAY play 1 [Diaboromon] Token for free.
fn inh_play_diaboromon(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && m.facts
                .as_ref()
                .is_some_and(|f| f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_3))
    }) {
        return Ok(Outcome::Nothing);
    }

    if !ctx.activation_gate(&PLAY_DIABOROMON_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT22-Diaboromon-Token".to_string(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-059",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 5 or less. Then, if you have [Arata Sanada] or [Eater Adam], your opponent's effects can't reduce this Digimon's DP or return it to hands or decks until their turn ends.",
                "【登場時】【進化時】登場コスト5以下の相手のデジモン1体を消滅させる。その後、自分の「真田アラタ」/「イーター・アダム」がいるなら、相手のターン終了まで、このデジモンは相手の効果でDPをマイナスされず、手札/デッキに戻らない。",
                "【登場時】【進化時】消滅對方1隻登場消耗值5以下的數碼寶貝。之後，若場上存在我方的「真田新」/「侵蝕者・亞當」，在對方回合結束前，此數碼寶貝不會因對方的效果減少DP值、放回手牌/卡組。",
                "【登场时】【进化时】消灭对方1只登场费用不高于5的数码宝贝。此后，若我方的场上存在“真田新”/“侵食者亚当”，则直到对方的回合结束为止，此数码宝贝不会因对方的效果而减少DP，不会放回到手牌/卡组。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with the [Unidentified] trait are deleted, you may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【お互いのターン】[ターンに1回]特徴に「種族不明」を持つ自分のデジモンが消滅したとき、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）トークン1体をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方擁有「種族不明」特徵的數碼寶貝消滅時，使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方拥有“种族不明”特征的数码宝贝被消灭时，可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inh_play_diaboromon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_diaboromon_token::CARD as DIABOROMON;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ARATA: CardDef = CardDef {
        number: "T-ARATA",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Unidentified] Digimon whose deletion drives the inherited Diaboromon-token box.
    static UNID: CardDef = CardDef {
        number: "T-UNID",
        name: "Unidmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        ctx.self_iid
                            .clone()
                            .clone()
                            .into_iter()
                            .map(|iid| crate::OpData::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TOPMON: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete the ≤5-cost opponent Digimon (not the 12-cost one). Without a named
    // Tamer, no immunity is granted.
    #[test]
    fn deletes_le5_cost_opponent_no_immunity_without_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC4, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // a black Lv.4 source
        g.players[0].hand = vec!["BT22-059".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // cost 4 ≤ 5 → deletable
        g.players[1].battle.push(inst(11, &["T-PRICEY"])); // cost 12 > 5 → safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5-cost foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12-cost foe survives (not ≤5)"
        );
        let inf = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("インフェルモン");
        assert!(
            !inf.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(_))),
            "no immunity granted without [Arata Sanada]/[Eater Adam]"
        );
    }

    // [On Play] (effect index 0): playing Infermon deletes the ≤5-cost opponent Digimon.
    #[test]
    fn on_play_deletes_le5_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-059".into()];
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        g.players[1].battle.push(inst(11, &["T-PRICEY"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // With [Arata Sanada], Infermon also gains the DP-reduction / return immunities.
    #[test]
    fn grants_immunities_with_arata() {
        let reg = Registry::new(vec![&CARD, &SRC4, &CHEAP, &ARATA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].battle.push(inst(2, &["T-ARATA"])); // [Arata Sanada] Tamer
        g.players[0].hand = vec!["BT22-059".into()];
        g.players[0].deck = vec!["T-SRC4".into()];
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let inf = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("インフェルモン");
        assert!(
            inf.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DpReductionByOpponentEffects)
            )),
            "the opponent-scoped DP immunity granted with [Arata Sanada]"
        );
        assert!(
            inf.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "the opponent-scoped return immunity granted with [Arata Sanada]"
        );
    }

    // 「相手のターン終了まで」 is read off the LIVE turn. Fired during the opponent's turn (here a
    // [Security] effect plays Infermon mid-attack), "their turn" is the turn already running, so
    // the immunities expire at ITS end — a fixed `UntilNextTurn` would keep protecting Infermon
    // through the opponent's whole turn and only drop at the end of yours.
    #[test]
    fn granted_on_the_opponents_turn_the_immunities_end_with_that_turn() {
        static SEC_PLAYER: CardDef = CardDef {
            number: "T-SECP",
            name: "SecPlaymon",
            card_type: CardType::Option,
            colors: &[Color::Black],
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                payment: Payment::WithoutPaying,
                                player: ctx.controller,
                                zone: Zone::Hand,
                                index: 0,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SEC_PLAYER, &PRICEY, &ARATA]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-ARATA"])); // the named Tamer the "Then" asks for
        g.players[0].hand = vec!["BT22-059".into()];
        g.players[0].security = vec!["T-SECP".into()];
        g.players[1].battle.push(inst(10, &["T-PRICEY"])); // cost 12 > 5 → nothing to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let inf = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT22-059"))
            .expect("Infermon entered from the [Security] play");
        let immunities: Vec<crate::Duration> = inf
            .buffs()
            .iter()
            .filter(|b| matches!(b.kind, BuffKind::Immune(_)))
            .map(|b| b.duration)
            .collect();
        assert_eq!(
            immunities,
            vec![crate::DurationData::ThisTurn, crate::DurationData::ThisTurn],
            "both immunities expire at the end of the turn that is already running"
        );
    }

    // Inherited [All Turns][OPT]: buried Infermon plays a [Diaboromon] token when a [Unidentified]
    // Digimon is deleted.
    // Both immunities are SCOPED: after the real grant (with [Arata Sanada]), your OWN reduction
    // and OWN bounce still apply; with the buffs live, the OPPONENT's are blocked. Revert the
    // grants to the unscoped variants → the own-side half fails; disable the scoped arms in
    // `Sim::immune_to_dp_reduction` / `Sim::immune_to_return` → the opponent half fails.
    #[test]
    fn immunities_scoped_to_opponent_effects_only() {
        // p0 [Main]: -3000 to iid 30 (Infermon, played below) then bounce it (OWN-side).
        static OWN_DRIVER: CardDef = CardDef {
            number: "T-OWND",
            name: "Owndrivermon",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(30),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(30),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: the same two ops against iid 1 from the OPPONENT's side.
        static OPP_DRIVER: CardDef = CardDef {
            number: "T-OPPD",
            name: "Oppdrivermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ARATA, &OWN_DRIVER, &OPP_DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-ARATA"]));
        g.players[0].battle.push(inst(3, &["T-OWND"]));
        g.players[0].hand = vec!["BT22-059".into()];
        let mut e = Engine::new(g, &reg);
        // Play Infermon (iid 30): no opponent Digimon to delete; the Arata gate grants both.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 30)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT22-059".to_string()),
            "your OWN effect still returns Infermon to hand"
        );
        // Opponent side: fresh board with the scoped buffs live; THEIR ops are both blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 7;
        g2.memory = -5;
        g2.next_iid = 40;
        let mut me2 = inst(1, &["BT22-059"]);
        me2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        me2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(me2);
        g2.players[1].battle.push(inst(10, &["T-OPPD"]));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        let c2 = e2.committed();
        assert!(
            c2.players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's effect can't return Infermon"
        );
        assert_eq!(
            crate::effective_dp(c2, &reg, 1),
            7000,
            "the OPPONENT's effect can't reduce the DP (printed 7000)"
        );
    }

    #[test]
    fn inherited_plays_diaboromon_on_unidentified_deleted() {
        let reg = Registry::new(vec![&CARD, &UNID, &TOPMON, &DIABOROMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Infermon BURIED under a top (its [Inherited] box is live); plus a [Unidentified] ally.
        g.players[0].battle.push(inst(1, &["BT22-059", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-UNID"])); // [Unidentified], self-deletes
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the free token play
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Unidentified] ally was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-Diaboromon-Token")),
            "a [Diaboromon] token was played for free by the inherited box"
        );
    }
}
