//! EX10-056 Bagramon（バグラモン） — Digimon / Purple / Lv.6 / DP 13000 / play cost 13 / Mega / Virus /
//!   [Demon Lord]/[Bagra Army].
//! Digivolve: Purple Lv.5: Cost 5.
//! [Effect]
//!   [On Play] [When Digivolving] You may place 1 of your opponent's Digimon as any of their other
//!     Digimon's bottom digivolution card or under any of their Tamers.
//!   [All Turns] [Once Per Turn] When any of your opponent's Digimon or Tamers digivolve or effects
//!     place cards under them, by trashing any 2 of this Digimon's digivolution cards, trash your
//!     opponent's top security card.
//! [Special Play Condition] DigiXros -2: 2 Digimon cards w/[Bagra Army] trait.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5142 — the "by trashing any 2" cost is all-or-nothing; trashing just 1 dv card can't meet it.
//!   Q5143 — placing under a Tamer that already has cards goes at the BOTTOM of the existing stack.
//!   Q5144 — the placed-under HOST (another opponent Digimon) must be affect-able by effects; an
//!           unaffected-by-effects host is not a legal destination (the op re-checks immunity).
//!   Q5145 — the placed opponent Digimon LEAVES the battle area; its own dv cards are trashed.
//!   Q5146 — a Tamer host does NOT gain the placed card's inherited effect.
//!   Q5148 — the [All Turns] effect does NOT trigger when a Digimon gets LINKED (only digivolve or
//!           under-placement; the `When` already handles this — link is a distinct event).
//!
//! - digivolve: printed "Purple Lv.5 Cost 5" (single-colour).
//!
//! - DigiXros -2: 2 [Bagra Army]-trait Digimon cards (two max-1 trait slots, cost_reduction 2).
//!
//! References: Q5166, Q5167, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_056::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_056::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::ex10_056::PLACE_SOURCE_PICK;
use crate::decision::prompt::catalog::ex10_056::SECURITY_TRASH_GATE;

/// The opponent's battle-area Tamers (the OR half the AND-only `Filter` can't express — a Tamer host
/// for the under-placement). The Digimon-host half is a plain `Filter::opponent_digimon().exclude`.
fn opponent_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: optional — place 1 opponent Digimon under another opponent
/// Digimon (bottom dv card) or under an opponent Tamer.
fn on_play_when_dig(ctx: &ActivationCtx) -> RunResult {
    let sources = ctx.all_digimons(Filter::opponent_digimon());
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mut hosts = sources.clone();
    hosts.extend(opponent_tamers(ctx));
    let pairs: Vec<_> = sources
        .iter()
        .flat_map(|source| {
            hosts
                .iter()
                .filter(move |&host| host != source)
                .map(move |host| (source.clone(), Some(host.clone())))
        })
        .collect();
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some((source, Some(host))) =
            ctx.pick_field_pairs_prompt(&pairs, &PLACE_SOURCE_PICK, &PLACE_HOST_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
            source,
            host,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::WhenOpponentDigimonOrTamerDigivolvesOrStackAdded`: when an opponent Digimon digivolves
/// OR an effect adds cards under an opponent Digimon/Tamer, by trashing 2 of THIS Digimon's own dv
/// cards, trash the opponent's top security card. Q5148: NOT on link (the `When` never fires there).
static OPP_DIGIVOLVE_OR_STACK_ADD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::OpponentDigivolvedOrStackAddedTo { owner, .. } = ctx.event.clone() else {
            return false;
        };

        if owner == ctx.controller {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SECURITY_TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 2,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let opp = 1 - ctx.controller;

            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: opp,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-056",
    name: "バグラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::BAGRA_ARMY],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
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
                "[On Play] [When Digivolving] You may place 1 of your opponent's Digimon as any of their other Digimon's bottom digivolution card or under any of their Tamers.",
                "【登場時】【進化時】相手のデジモン1体を他の相手のデジモンの進化元の下かテイマーの下に置ける。",
                "【登場時】【進化時】可將對方1隻數碼寶貝放置在對方其他的數碼寶貝的進化元下面或馴獸師下面。",
                "【登场时】【进化时】可以将对方的1只数码宝贝置于对方其它数码宝贝的进化源最下方或驯兽师下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon or Tamers digivolve or effects place cards under them, by trashing any 2 of this Digimon's digivolution cards, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]相手のデジモン/テイマーが進化したときか相手のデジモン/テイマーの下にカードが効果で置かれたとき、このデジモンの進化元を選んで2枚破棄することで、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝/馴獸師進化時或卡片因效果放置在對方的數碼寶貝/馴獸師下面時，選擇並廢除2張此數碼寶貝的進化元卡，並從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝/驯兽师进化时，或当卡牌因效果被置于对方数码宝贝/驯兽师的下方时，可选择并丢弃此数码宝贝的2张进化源，并丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentDigimonOrTamerDigivolvesOrStackAdded,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &OPP_DIGIVOLVE_OR_STACK_ADD_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Lv.3 → Lv.4 digivolve fodder to drive the M4 reactor.
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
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
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 13000);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["魔王型", "バグラ軍"]
        );
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple]);
        assert_eq!(CARD.digivolve[0].cost, 5);
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(
            CARD.digixros[0].materials.len(),
            2,
            "DigiXros -2: 2 [Bagra Army]"
        );
    }

    // box #0 [On Play] (real drive): playing Bagramon places an opponent Digimon under their Tamer —
    // the placed Digimon LEAVES the battle area (Q5145) and lands at the bottom (Q5143).
    #[test]
    fn on_play_real_places_opp_digimon_under_opp_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &UNDER]);
        let mut g = base();
        g.memory = 13; // play cost 13
        g.players[0].hand = vec!["EX10-056".into()];
        // Opp Digimon (iid 10) WITH an under-card + an opp Tamer host (iid 11).
        g.players[1].battle.push(inst(10, &["T-U", "T-OPP"])); // top T-OPP, under T-U
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the placed Digimon left the battle area"
        );
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("the Tamer host");
        assert_eq!(
            tamer.stack(),
            vec!["T-OPP".to_string(), "T-OTAM".to_string()],
            "it went UNDER the Tamer"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-U"),
            "the placed Digimon's own digivolution card was trashed (Q5145)"
        );
    }

    // box #1 [When Digivolving] (real drive): the same body off a purple Lv.5 source (cost 5).
    #[test]
    fn when_digivolving_real_places_opp_digimon_under_opp_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP, &OPP_TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"])); // the digivolve source
        g.players[0].hand = vec!["EX10-056".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] moved the opponent Digimon off the field"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-OPP".to_string(), "T-OTAM".to_string()]),
            "it landed under the Tamer"
        );
    }

    // [On Play]: place an opp Digimon under an opp Tamer (bottom). The placed Digimon leaves; its own
    // dv card is trashed (Q5145). Q5143: placed at the bottom of any existing under-Tamer stack.
    #[test]
    fn places_opp_digimon_under_opp_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &UNDER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-056"]));
        // Opp Digimon (iid 10) WITH an under-card + an opp Tamer host (iid 11).
        g.players[1].battle.push(inst(10, &["T-U", "T-OPP"])); // top T-OPP, under T-U
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1,
        ]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-056".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::PlaceUnderAsDigivolution {
                        source: expected_instance_0,
                        host: expected_instance_1
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)) && expected_instance_1.eq(&ctx.game.test_reference(11)))),
                "places the opp Digimon under the opp Tamer, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Declining the gate → nothing happens (single optional "you may").
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-056"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Iids(vec![10]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-056".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(matches!(
            on_play_when_dig(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [All Turns][OPT]: an opponent digivolve, with ≥2 own dv cards to pay, trashes the opponent's top
    // security card. Drives the full engine path (the M4 observer sweep).
    // An under-card that guards ITSELF from effect-trashing while it sits in a
    // digivolution stack ([X Antibody]'s inherited clause, `UnderCardGuard::NameIs`).
    static GUARDED_UNDER: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("X抗体") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // Q5142: an unpayable two-card condition cannot be chosen.
    #[test]
    fn a_guarded_digivolution_card_withholds_the_security_trash() {
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER, &GUARDED_UNDER, &LV3, &LV4, &SEC]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 9;
        g.memory = -3;
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-XAB", "EX10-056"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into()), SecCard::down("T-SEC".into())];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "unpayable cost must not ask for consent"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before,
            "unpayable cost leaves security unchanged"
        );
        assert_eq!(c.players[0].battle[0].stack().len(), 3);
        let bagra = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("バグラモン");
        assert!(
            bagra.stack().iter().any(|c| c == "T-XAB"),
            "the guarded [X Antibody] stayed in the stack"
        );
    }

    #[test]
    fn opponent_digivolve_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER, &LV3, &LV4, &SEC]);
        let mut g = base();
        g.turn = 1; // opponent's (p1's) turn — they digivolve
        g.turn_count = 9;
        g.memory = -3;
        // p0's Bagramon (the observer) over 2 dv cards to pay the cost.
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX10-056"]));
        // p1's Lv.3 source + a Lv.4 hand card to digivolve into.
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into()), SecCard::down("T-SEC".into())];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the opponent's top security card was trashed by the M4 reactor"
        );
        let bagra = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("バグラモン");
        assert_eq!(
            bagra.stack().len(),
            1,
            "2 of Bagramon's own dv cards were trashed as the cost"
        );
    }

    // With only 1 dv card the M4 cost is unpayable → the opponent's security is NOT trashed.
    #[test]
    fn one_dv_card_cannot_pay_m4_cost() {
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER, &LV3, &LV4, &SEC]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 9;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-U", "EX10-056"])); // only 1 dv card
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into()), SecCard::down("T-SEC".into())];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            sec_before,
            "the M4 cost (2 dv cards) is unpayable with 1 dv card → no security trash"
        );
    }
}
