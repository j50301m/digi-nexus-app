//! EX9-056 HiAndromon ACE（ハイアンドロモンACE） — Digimon / Black・Yellow / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Cyborg]/[DM]/[Ver.3].
//! Digivolve (standard): Black・Yellow Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   [On Play] [When Digivolving] By placing 1 8000 DP or lower Digimon as the bottom security card,
//!     trash your opponent's top security card.
//!   [All Turns] [Once Per Turn] When any of your [Ver.3] trait Digimon would leave the battle area, by
//!     trashing your top security card, they don't leave.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega ACE prints no inherited box)
//! [Security] (none)
//!
//! References: Q4813, Q4814, Q4815, §15-7, §15-7-2, §15-7-4, §2-3-1-4, §4-24.

use crate::card_query::catalog::ex9_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_056::KEEP_GATE;
use crate::decision::prompt::catalog::ex9_056::PLACE_PICK;
use crate::decision::prompt::catalog::ex9_056::PLACE_SECURITY_GATE;

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX9-056");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: §15-7 cost — place 1 8000-DP-or-lower Digimon (either side, Q4813)
/// as the bottom security card; once paid, trash the opponent's top security card. No payable Digimon
/// ⇒ the whole effect is skipped.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_SECURITY_GATE),
    payment: CostPlan::One(CostPart::FieldToSecurity {
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::any_digimon().max_dp(8000)),
            prompt: &PLACE_PICK,
            auto_single: false,
        },
        top: false,
        face_up: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let opp = 1 - ctx.controller;
        {
            Ok(Outcome::Sequence(vec![
                // The benefit: trash the opponent's top security card.
                Op::TrashSecurityTop { player: opp, n: 1 },
            ]))
        }
    }),
});

/// `[All Turns][OPT]` board-wide leave prevent: when any of YOUR [Ver.3] Digimon would leave (ANY
/// cause), by trashing your top security card, they don't leave. Q4814: protects HiAndromon itself;
/// Q4815 batch: one payment covers every simultaneous [Ver.3] leaver.
static VER3_LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                true && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && d.matches_trait(&query::TRAIT_EXACT_1)
                })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static VER3_LEAVE_PREVENT_STAGES: EffectStage = VER3_LEAVE_PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX9-056",
    name: "ハイアンドロモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DM] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_3,
    ],
    also_named: &["ハイアンドロモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 8000 DP or lower Digimon as the bottom security card, trash your opponent's top security card.",
                "【登場時】【進化時】DP8000以下のデジモン1体をセキュリティの下に置くことで、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】將1隻DP值8000以下的數碼寶貝放置在安全區下面，並從對方安全區最上面廢除1張卡片。",
                "【登场时】【进化时】可将1只DP不高于8000的数码宝贝置于安防区最下方，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Ver.3] trait Digimon would leave the battle area, by trashing your top security card, they don't leave.",
                "【お互いのターン】[ターンに1回]特徴に「Ver.3」を持つ自分のデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「Ver.3」特徵的數碼寶貝即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“Ver.3”特征的数码宝贝将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使该数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &VER3_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An 8000-DP Digimon (≤8000 → a legal place-as-security cost).
    static DP8: CardDef = CardDef {
        number: "T-DP8",
        name: "Dp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A 9000-DP Digimon (>8000 → NOT a legal cost).
    static DP9: CardDef = CardDef {
        number: "T-DP9",
        name: "Dp9mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A [Ver.3] Digimon with no protection of its own — the leave-prevent victim.
    static V3: CardDef = CardDef {
        number: "T-V3",
        name: "Verthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VER_3],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    // A colourless opponent Option deleting the [Ver.3] victim (iid 6) — the effect-deletion vehicle.
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleteroption",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(6),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // [Main]: deletes iids 6 AND 7 in ONE effect (the Q4815 simultaneous batch).
    static MASSDEL: CardDef = CardDef {
        number: "T-MASSDEL",
        name: "Massdeloption",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(6), ctx.game.test_reference(7)],
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn sec(n: usize) -> Vec<SecCard> {
        (0..n).map(|_| SecCard::down("T-FILL".into())).collect()
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [On Play]: place an 8000-DP-or-lower Digimon as the bottom security card, then trash the
    // opponent's top security card. Revert-proof: the 9000-DP Digimon is NOT a legal cost.
    #[test]
    fn on_play_places_le8000_then_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &DP8, &DP9, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX9-056"]));
        g.players[0].battle.push(inst(2, &["T-DP8"])); // 8000 — a legal cost
        g.players[0].battle.push(inst(3, &["T-DP9"])); // 9000 — NOT a legal cost
        g.players[1].security = sec(2);
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-056".into()),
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
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::FieldToSecurity {
                    iid: 2,
                    top: false,
                    face_up: false
                }
            )),
            "the 8000-DP Digimon placed as the bottom security card, got {ops:?}"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
            "the opponent's top security card is trashed, got {ops:?}"
        );
    }

    // A Black Lv.5 body: the printed Black Lv.5 digivolve line's source (and the ＜Blast Digivolve＞
    // source). At 6000 DP it also stays clear of the 12000 DP HiAndromon it turns into.
    static B5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // effect[0] `{Hand}[Counter] ＜Blast Digivolve＞`: while defending, the attacked Black Lv.5
    // digivolves into HiAndromon for free and wins the battle it was going to lose. Neither body is
    // 8000 DP or lower afterwards, so the [When Digivolving] cost is unpayable and asks nothing.
    #[test]
    fn hand_counter_blasts_the_attacked_target_into_this_card() {
        let reg = Registry::new(vec![&CARD, &B5, &DP9, &FILL]);
        let mut g = base();
        g.turn = 1; // p1 attacks
        g.memory = -5; // favours the attacker's own turn
        g.players[0].hand = vec!["EX9-056".into()];
        let mut target = inst(1, &["T-B5"]);
        target.suspended = true; // §11-2: only a suspended Digimon may be attacked
        g.players[0].battle.push(target);
        g.players[0].deck = vec!["T-FILL".into()]; // the §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-DP9"])); // 9000 DP attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ], // the lone ＜Blast Digivolve＞ source
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-B5".to_string(), "EX9-056".to_string()]),
            "the attacked Lv.5 became HiAndromon for free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000 DP attacker lost to the now-12000 DP defender"
        );
    }

    // effect[1] `[On Play]` end-to-end: playing HiAndromon pays the cost with its own 8000 DP ally
    // (bottom of ITS owner's security) and trashes the opponent's top security card.
    #[test]
    fn on_play_end_to_end_places_then_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &DP8, &DP9, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX9-056".into()];
        g.players[0].battle.push(inst(2, &["T-DP8"])); // 8000 — the only legal cost
        g.players[0].battle.push(inst(3, &["T-DP9"])); // 9000 — not a legal cost
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the 8000 DP Digimon left the battle area as the cost"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "…onto its OWN owner's security stack"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed"
        );
        assert_eq!(c.memory, 10 - 7, "the printed play cost was paid");
    }

    // effect[2] `[When Digivolving]`: the same body off a real digivolve registration, paying with a
    // separate 8000 DP ally (HiAndromon's own 12000 DP is over the cap).
    #[test]
    fn when_digivolving_end_to_end_places_then_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &B5, &DP8, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-B5"])); // Black Lv.5 ⇒ the cost-4 line
        g.players[0].battle.push(inst(2, &["T-DP8"])); // 8000 — the only legal cost
        g.players[0].hand = vec!["EX9-056".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![1],
            "only the digivolved HiAndromon is left on the board"
        );
        assert_eq!(c.players[0].security.len(), 1);
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed"
        );
        assert_eq!(c.memory, 10 - 4, "the Black Lv.5 line cost 4");
    }

    // §15-7-4: putting a Digimon into security is the player's choice — declining keeps the ally on
    // the board and leaves the opponent's security alone.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &DP8, &DP9, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX9-056".into()];
        g.players[0].battle.push(inst(2, &["T-DP8"]));
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("a readable decision").clone();
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&PLACE_SECURITY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            saw_gate,
            "the security-placement cost was offered as a gate"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "declined → the 8000 DP ally stays on the board"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "declined → the opponent's security is untouched"
        );
    }

    // [On Play]: with NO 8000-DP-or-lower Digimon the cost is unpayable → the whole effect is skipped.
    #[test]
    fn on_play_skipped_when_cost_unpayable() {
        let reg = Registry::new(vec![&CARD, &DP9, &FILL]);
        let no: [Answer; 0] = [];
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX9-056"]));
        g.players[0].battle.push(inst(3, &["T-DP9"])); // only a 9000-DP Digimon (>8000)
        g.players[1].security = sec(2);
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-056".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no ≤8000-DP Digimon → the cost is unpayable → nothing happens"
        );
    }

    // [All Turns][OPT]: an effect deletion of a [Ver.3] Digimon is prevented by trashing your top
    // security; declining lets it die. Engine-driven, revert-proof for the prevent + the cost.
    #[test]
    fn ver3_leave_prevented_when_paid() {
        let reg = Registry::new(vec![&CARD, &V3, &DEL, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![inst(5, &["EX9-056"]), inst(6, &["T-V3"])];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the [Ver.3] Digimon's leave was prevented"
        );
        assert_eq!(c.players[1].security.len(), 1, "the cost was paid");

        // Decline: the deletion goes through.
        let reg = Registry::new(vec![&CARD, &V3, &DEL, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![inst(5, &["EX9-056"]), inst(6, &["T-V3"])];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "declined → the deletion went through"
        );
        assert_eq!(c.players[1].security.len(), 2, "nothing paid");
    }

    // Q4815 batch: ONE opponent effect deletes TWO [Ver.3] Digimon at once → the single activation
    // (one security trash) protects both. Revert-proof: without the batch shield the second dies.
    #[test]
    fn one_activation_saves_all_simultaneous_ver3() {
        let reg = Registry::new(vec![&CARD, &V3, &MASSDEL, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["T-MASSDEL".into()];
        g.players[1].battle = vec![
            inst(5, &["EX9-056"]),
            inst(6, &["T-V3"]),
            inst(7, &["T-V3"]),
        ];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "no second gate for the second simultaneous leaver (Q4815)"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "leaver #1 stayed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 7),
            "leaver #2 covered by the SAME activation (Q4815)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "exactly ONE security card paid for the whole batch"
        );
    }
}
