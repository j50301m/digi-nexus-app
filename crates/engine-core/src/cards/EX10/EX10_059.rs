//! EX10-059 DarknessBagramon（ダークネスバグラモン） — Digimon / Purple・Black / Lv.7 / DP 16000 / play cost 16 / Mega /
//!   Virus / [Composite]/[Bagra Army].
//! Digivolve: Purple・Black Lv.6: Cost 6.
//! [Effect]
//!   [On Play] [When Digivolving] Choose 1 card in your opponent's hand without looking and place it as
//!     any of their Digimon's bottom digivolution card or under any of their Tamers. Then, by placing 3
//!     [Bagra Army] trait Digimon cards from your trash as this Digimon's top digivolution cards, delete
//!     1 of their Digimon or Tamers with cards under it.
//!   [All Turns] This Digimon gains all [All Turns] effects on all level 6 [Bagra Army] trait Digimon
//!     cards in its digivolution cards.
//! [Special Play Condition] DigiXros -3: [Bagramon]×[DarkKnightmon].
//! [Inherited] (none — a Lv.7 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5161 — the "by placing 3" is all-or-nothing; placing just 2 [Bagra Army] cards can't meet it (so
//!           the "by … delete" clause does not happen with < 3 in the trash).
//!   Q5162 — placing the blind hand card under a Tamer that already has cards goes at the BOTTOM.
//!   Q5163 — the blind card can't be placed under an opponent Digimon that isn't affected by effects; if
//!           that is their only Digimon and they have no Tamers, you still choose a hand card blindly but
//!           it can't be placed (a no-op — the card stays in the opponent's hand).
//!   Q5164 — a Tamer host does NOT gain the placed card's inherited effect.
//!   Q5166/Q5167 — the placement of the blind hand card under an opponent Digimon fires the absorbed
//!           EX10-056 [Bagramon] [All Turns] `WhenOpponentDigivolvesOrStackAdded` (see [All Turns] box).
//!   Q5168 — deleting an opponent Digimon fires the absorbed EX10-058 [Lilithmon] [All Turns] box.
//!   Q5169 — the absorbed EX10-055 [Tactimon] [All Turns] leave-prevent triggers for DarknessBagramon.
//!
//! - digivolve: printed dual-colour "Purple・Black Lv.6 Cost 6" = §4-24 colour OR → two single-colour
//!   `DigivolveReq` lines.
//!
//! - DigiXros -3: [Bagramon]×[DarkKnightmon] (two max-1 name slots, cost_reduction 3).
//!
//! References: Q5166-Q5169, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_059::BLIND_HOST_PICK;
use crate::decision::prompt::catalog::ex10_059::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_059::PLACE3_GATE;
use crate::decision::prompt::catalog::ex10_059::PLACE3_PICK;

/// A [Bagra Army]-trait Digimon CARD (the trash-placement material). Reads the printed def's traits.
fn is_bagra_army_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex10_059::TRAIT_EXACT_1.matches(&d)
}

/// The opponent's battle-area "Digimon or Tamer" instances (a host for the blind-place). The OR set
/// the AND-only `Filter` can't express (the ST17-08 idiom); immunity is enforced at op resolution.
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// The opponent's "Digimon or Tamer WITH cards under it" (stack.len() > 1 — a top plus ≥ 1 dv card).
/// The `Filter` has no min-dv-cards dimension, so this is computed here (the EX8-055 cross-stack idiom).
fn opponent_hosts_with_under_cards(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| i.digivolution_len() >= 1)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: (1) blind opp-hand card → opp Digimon/Tamer stack; (2) then, by
/// placing exactly 3 [Bagra Army] trash Digimon as TOP dv cards, delete 1 opp Digimon/Tamer with under-cards.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // (1) "Choose 1 card in your opponent's hand without looking and place it as any of their Digimon's
        //     bottom dv card or under any of their Tamers." Only when the opponent HAS a hand card AND at
        //     least one host exists (mandatory — not a "may"). The blind card + immunity fail-close (Q5163)
        //     are the op's job; the run only supplies the chosen host.
        let opp = 1 - ctx.controller;
        let opp_has_hand = ctx.game.hand_len(opp) > 0;
        if opp_has_hand {
            let hosts = opponent_digimon_or_tamer(ctx);
            if !hosts.is_empty()
                && let Some(host) = ctx
                    .pick_from_iids_prompt(hosts, 1, 1, &BLIND_HOST_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::BlindPlaceOpponentHandCardUnder { host });
            }
        }

        Ok(ops)
    },
    next: &PLACE_THREE_COST_STAGES,
};

static PLACE_THREE_COST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE3_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: is_bagra_army_digimon,
        count: CostCardCount::Exact(3),
        auto_all: false,
        prompt: &PLACE3_PICK,
        below_top: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        {
            // "delete 1 of their Digimon or Tamers with cards under it" (stack.len() > 1).
            let victims = opponent_hosts_with_under_cards(ctx);
            if victims.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(v) = ctx
                .pick_from_iids_prompt(victims, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: v }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-059",
    name: "ダークネスバグラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::BAGRA_ARMY],
    // [All Turns]: gains all [All Turns] effects on all Lv.6 [Bagra Army] under-cards (NEW-2, Q5166-Q5169).
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Traits {
            traits: &["バグラ軍"],
            level: Some(6),
        },
        subset: EffectSubset::AllTurns,
    }],
    digixros: &[XrosReq {
        // DigiXros -3: [Bagramon]×[DarkKnightmon] — two distinct name slots.
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バグラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ダークナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Choose 1 card in your opponent's hand without looking and place it as any of their Digimon's bottom digivolution card or under any of their Tamers. Then, by placing 3 [Bagra Army] trait Digimon cards from your trash as this Digimon's top digivolution cards, delete 1 of their Digimon or Tamers with cards under it.",
                "【登場時】【進化時】相手の手札1枚を見ないで選び、相手のデジモンの進化元の下かテイマーの下に置く。その後、自分のトラッシュから、特徴に「バグラ軍」を持つデジモンカード3枚をこのデジモンの進化元の上に置くことで、下にカードがある相手のデジモン/テイマー1体を消滅させる。",
                "【登場時】【進化時】不查看並選擇對方1張手牌，放置在對方的數碼寶貝的進化元下面或馴獸師下面。之後，從我方廢卡區中，將3張擁有「巴古拉軍」特徵的數碼寶貝卡放置在此數碼寶貝的進化元上面，消滅對方1隻下面有卡片的數碼寶貝/馴獸師。",
                "【登场时】【进化时】不确认手牌内容而选择对方的1张手牌，并将其置于对方数码宝贝的进化源最下方或驯兽师下方。此后，可从我方的废弃区中，将3张拥有“巴格拉军”特征的数码宝贝卡牌置于此数码宝贝的进化源最上方，并消灭对方1只下方存在卡牌的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all [All Turns] effects on all level 6 [Bagra Army] trait Digimon cards in its digivolution cards.",
                "【お互いのターン】このデジモンは、このデジモンの進化元にある特徴に「バグラ軍」を持つLv.6のデジモンカード全ての【お互いのターン】効果全てを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中擁有「巴古拉軍」特徵Lv.6的數碼寶貝卡全數【雙方回合】的全部效果。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中所有拥有“巴格拉军”特征的Lv.6数码宝贝卡牌的所有【双方的回合】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BAGRA_DIGI: CardDef = CardDef {
        number: "T-BAG",
        name: "Bagraunder",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An EX10-056-like Lv.6 [Bagra Army] under-card whose [All Turns]
    // `WhenOpponentDigivolvesOrStackAdded` box gains 7 memory (for the absorption test), mirroring
    // blind_placement_and_leave_reactions_tests.rs::new2_absorbs_only_all_turns_box_of_lv6_trait_under_card.
    static LV6_UNDER: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6under",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        effects: &[Effect::new(
            When::WhenOpponentDigivolvesOrStackAdded,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 7,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] places its own hand card under the OPPONENT's Digimon (iid 10) — fires
    // WhenOpponentDigivolvesOrStackAdded for p0's absorbing DarknessBagramon.
    static OPP_STACK_ADDER: CardDef = CardDef {
        number: "T-OPPADD",
        name: "Oppadder",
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
                        crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(10),
                            hand_index: 0,
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 7);
        assert_eq!(CARD.dp, 16000);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["合成型", "バグラ軍"]
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "dual-colour Lv.6 line → two single-colour OR-lines"
        );
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Black]);
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Traits {
                traits: &["バグラ軍"],
                level: Some(6)
            }
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 3);
        assert_eq!(
            CARD.digixros[0].materials.len(),
            2,
            "DigiXros -3: [Bagramon]×[DarkKnightmon]"
        );
        assert!(matches!(
            CARD.digixros[0].materials[0].name,
            NameRequirement::Exact(["バグラモン"])
        ));
        assert!(matches!(
            CARD.digixros[0].materials[1].name,
            NameRequirement::Exact(["ダークナイトモン"])
        ));
    }

    // [On Play] engine-driven: blind opp-hand card under an opp Digimon, then place 3 [Bagra Army]
    // from trash as TOP dv cards + delete 1 opp with under-cards.
    #[test]
    fn on_play_engine_blind_place_then_place3_and_delete_host_with_under() {
        let reg = Registry::new(vec![&CARD, &BAGRA_DIGI, &OPP, &UNDER, &HANDCARD]);
        let mut g = base();
        g.memory = 10; // all 16 is affordable across the 20-space memory gauge
        g.players[0].hand = vec!["EX10-059".into()];
        g.players[0].trash = vec!["T-BAG".into(), "T-BAG".into(), "T-BAG".into()]; // 3 [Bagra Army]
        // Opp: iid 10 bare (the blind-place host), iid 11 with an under-card (the delete target).
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-U", "T-OPP"]));
        g.players[1].hand = vec!["T-HC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10]),         // blind-place host = iid 10
                Answer::Indices(vec![0, 1, 2]), // pay the place-3 cost
                Answer::Indices(vec![0, 1, 2]), // place all 3 trashed [Bagra Army]
                Answer::Iids(vec![11]),         // delete the host WITH under-cards
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].hand.is_empty(),
            "the blind-placed card left the opponent's hand"
        );
        let blind_host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the blind-place host is still on the board");
        assert!(
            blind_host.stack().contains(&"T-HC".to_string()) && blind_host.stack().len() == 2,
            "the opponent's hand card was placed under iid 10, got {:?}",
            blind_host.stack()
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp host WITH under-cards (iid 11) was deleted"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "all 3 [Bagra Army] cards left the trash"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-059"))
            .expect("DarknessBagramon is on the field");
        assert_eq!(
            me.stack().len(),
            4,
            "the 3 [Bagra Army] cards became this Digimon's TOP digivolution cards, got {:?}",
            me.stack()
        );
    }

    // box #1 [When Digivolving] (real drive): the same body off a purple Lv.6 source (cost 6).
    #[test]
    fn when_digivolving_engine_blind_place_then_place3_and_delete_host_with_under() {
        // A plain purple Lv.6 source (no [All Turns] box, so nothing is absorbed here).
        static SRC6: CardDef = CardDef {
            number: "T-S6",
            name: "Src6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC6, &BAGRA_DIGI, &OPP, &UNDER, &HANDCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S6"])); // the digivolve source
        g.players[0].hand = vec!["EX10-059".into()];
        g.players[0].deck = vec!["T-S6".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-BAG".into(), "T-BAG".into(), "T-BAG".into()]; // 3 [Bagra Army]
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the blind-place host
        g.players[1].battle.push(inst(11, &["T-U", "T-OPP"])); // the delete target (has under-cards)
        g.players[1].hand = vec!["T-HC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]),         // blind-place host = iid 10
                Answer::Indices(vec![0, 1, 2]), // pay the place-3 cost
                Answer::Indices(vec![0, 1, 2]), // place all 3 trashed [Bagra Army]
                Answer::Iids(vec![11]),         // delete the host WITH under-cards
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].hand.is_empty(),
            "the blind-placed card left the opponent's hand"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-HC".to_string(), "T-OPP".to_string()]),
            "the opponent's hand card went under iid 10"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp host WITH under-cards was deleted"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "all 3 [Bagra Army] were paid"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved DarknessBagramon");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX10-059"),
            "it is the active top"
        );
        assert_eq!(
            me.stack().len(),
            5,
            "source + 3 placed [Bagra Army] + DarknessBagramon, got {:?}",
            me.stack()
        );
    }

    // Q5161 engine-driven: with only 2 [Bagra Army] cards in the trash the "by … delete" clause is
    // skipped (the blind place still happens). Revert-proof on the ≥3 gate.
    #[test]
    fn on_play_engine_fewer_than_three_bagra_skips_place3_and_delete() {
        let reg = Registry::new(vec![&CARD, &BAGRA_DIGI, &OPP, &UNDER, &HANDCARD]);
        let mut g = base();
        g.memory = 10; // the full 16 is affordable
        g.players[0].hand = vec!["EX10-059".into()];
        g.players[0].trash = vec!["T-BAG".into(), "T-BAG".into()]; // only 2 [Bagra Army]
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-U", "T-OPP"]));
        g.players[1].hand = vec!["T-HC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])], // only the blind host pick — no place3 gate should appear
        );
        let c = e.committed();
        assert!(
            c.players[1].hand.is_empty(),
            "the blind place still happens"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.stack().contains(&"T-HC".to_string())),
            "the opponent's hand card was placed under iid 10"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no delete without paying the place-3 cost — the under-card host survives"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-BAG".to_string(), "T-BAG".to_string()],
            "the trash is untouched — no place3 with < 3 [Bagra Army]"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-059"))
            .expect("DarknessBagramon is on the field");
        assert_eq!(me.stack().len(), 1, "no digivolution cards were added");
    }

    // NEW-2 absorption end-to-end: bury a Lv.6 [Bagra Army] under-card (with an [All Turns]
    // WhenOpponentDigivolvesOrStackAdded box) under DarknessBagramon; when the opponent's Digimon gains
    // an under-card, the absorbed box fires FOR DarknessBagramon (+7 memory). Mirrors
    // blind_placement_and_leave_reactions_tests.rs::new2_absorbs_only_all_turns_box_of_lv6_trait_under_card.
    #[test]
    fn absorbs_lv6_bagra_all_turns_box() {
        let reg = Registry::new(vec![&CARD, &LV6_UNDER, &OPP_STACK_ADDER, &OPP]);
        let mut g = base();
        g.memory = 0;
        // p0 DarknessBagramon (iid 1) with the Lv.6 [Bagra Army] under-card buried below it.
        g.players[0].battle.push(inst(1, &["T-LV6", "EX10-059"]));
        g.players[0].battle.push(inst(2, &["T-OPPADD"]));
        // p1 (opponent) Digimon whose stack will grow; its owner's hand supplies the placed card.
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].hand = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            7,
            "the absorbed Lv.6 [Bagra Army] [All Turns] box fired for DarknessBagramon (+7)"
        );
    }
}
