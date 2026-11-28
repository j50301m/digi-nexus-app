//! EX8-064 Boltboutamon（ボルトバウタモン） — Digimon / Purple・Black・Yellow / Lv.7 / DP 15000 / play cost 15 / Mega /
//!   Virus / [Wizard]/[NSo].
//! Digivolve: Purple・Black・Yellow Lv.6: Cost 5 (THREE single-colour §4-24 OR lines).
//! [Special Digivolution Condition]
//!   [DNA Digivolve] Purple/black Lv.6 + yellow/green Lv.6: Cost 0.
//!   [DNA Digivolve] [Piedmon] + [Myotismon]: Cost 0.   ← name-slot line (see below).
//! [Effect]
//!   [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon and, for the turn, all of their
//!     Digimon get -6000 DP. Then, if DNA digivolving, you may play up to 10 play cost's total worth of
//!     [NSo] trait Digimon cards from your trash without paying the cost.
//!   [All Turns] [Once Per Turn] When other Digimon are deleted, trash your opponent's top security card.
//! [Inherited] (none — a Lv.7 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q3951.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_064::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex8_064::PLAY_TRASH;

/// `[When Digivolving]`: ＜De-Digivolve 3＞ 1 opponent Digimon, -6000 DP to all their Digimon for the
/// turn, then (if DNA digivolving) play up to 10 play-cost's total of [NSo] Digimon from your trash.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    // (a) ＜De-Digivolve 3＞ 1 opponent Digimon — mandatory, skipped when none exist.
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve { iid, max: 3 }],
            |ctx, _| after_dedigivolve(ctx),
        ));
    }
    after_dedigivolve(ctx)
}

fn after_dedigivolve(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: -6000,
        restriction: None,
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }];
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        dna_play_from_trash(ctx)
    }))
}

fn dna_play_from_trash(ctx: &Ctx) -> RunResult {
    // DNA-only optional tail, read after the De-Digivolve and all-DP step.
    let mut ops = Vec::new();
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_cards_sum_capped_play_cost_prompt(
                ctx.controller,
                CardZone::Trash,
                CardFilter::any()
                    .card_type(CardType::Digimon)
                    .with_trait(&crate::card_query::catalog::ex8_064::TRAIT_EXACT_1),
                10,
                &PLAY_TRASH,
            ),
        )?;
        ops = Simultaneous::PlayWithoutPaying {
            sources: picks
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player: ctx.controller,
                    zone: Zone::Trash,
                    index,
                })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][Once Per Turn]` (`When::OnAnyDeletion`): when another Digimon (either side) is deleted,
/// trash the opponent's top security card.
fn on_other_deleted_trash_security(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    // Broadcast `Event::Deleted` — "OTHER Digimon" ⇒ exclude this instance.
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-064",
    name: "ボルトバウタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // §4-24: printed Purple・Black・Yellow Lv.6 Cost 5 = three single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Purple/black Lv.6 + yellow/green Lv.6: Cost 0 = {Purple,Black}×{Yellow,Green} = 4
    // `DnaReq`. Line 5 = "[Piedmon] + [Myotismon]: Cost 0", its per-side names carried by the
    // index-aligned NEW-3 `dna_card_reqs` entry.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            cost: 0,
        },
        // "[Piedmon] + [Myotismon]: Cost 0" — a name-only line, names on `dna_card_reqs[4]`.
        DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: None,
            },
            right: DnaSourceSpec {
                color: None,
                level: None,
            },
            cost: 0,
        },
    ],
    // Index-aligned with `dna`: the 4 colour lines are name-free; line 5 is the named line.
    // Brackets-only "[X]" = §2-3-1-2 EXACT names: a [VenomMyotismon] /
    // [Myotismon (X Antibody)] must NOT fill the [Myotismon] side; an ACE still qualifies
    // through its `also_named` alias.
    dna_card_reqs: &[
        [None, None],
        [None, None],
        [None, None],
        [None, None],
        [
            Some(DnaCardReq::Is("ピエモン")),
            Some(DnaCardReq::Is("ヴァンデモン")),
        ],
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::NSO],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon and, for the turn, all of their Digimon get -6000 DP. Then, if DNA digivolving, you may play up to 10 play cost's total worth of [NSo] trait Digimon cards from your trash without paying the cost.",
                "【進化時】相手のデジモン1体を≪退化3≫し、ターン終了まで、相手のデジモン全てをDP-6000。その後、ジョグレス進化していたなら、自分のトラッシュから、特徴に「NSo」を持つデジモンカードを登場コスト合計10まで、コストを支払わずに登場できる。",
                "【進化時】將對方1隻數碼寶貝《退化3》、在回合結束前，對方全數數碼寶貝的DP值-6000。之後，若進行合體進化，從我方廢卡區中，其中擁有「NSo」特徵合計在登場消耗值10以內的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】将对方的1只数码宝贝《退化3》，且直到回合结束为止，对方所有数码宝贝的DP-6000。此后，若进行了合步进化，则可以从我方的废弃区中，不支付费用登场拥有“NSo”特征且登场费用合计最多为10的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon are deleted, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当其它数码宝贝被消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn deleted_facts(
        game: &Game,
        registry: &Registry,
        owner: Pid,
        iid: crate::Iid,
        top: &str,
    ) -> Option<crate::state::CardAtEvent> {
        let mut before = game.clone();
        for player in &mut before.players {
            player.battle.retain(|i| i.iid != iid);
        }
        before.players[owner]
            .battle
            .push(Instance::new(iid, vec![top.into()]));
        Some(
            crate::state::CardAtEvent::capture(&before, registry, iid).expect("deleted card facts"),
        )
    }

    // An opponent Digimon with digivolution cards (a ＜De-Digivolve＞ target) and 7000 DP.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [NSo] Digimon in the trash, play cost 5 (a legal ≤10 trash-play candidate).
    static NSO5: CardDef = CardDef {
        number: "T-NSO5",
        name: "Nso5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A non-[NSo] trash Digimon (never a trash-play candidate) and a high-cost [NSo] (> 10 alone).
    static PLAIN_TRASH: CardDef = CardDef {
        number: "T-PLT",
        name: "Plaintrashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 Purple source Boltboutamon can standard-digivolve onto (Purple Lv.6 Cost 5).
    static P6: CardDef = CardDef {
        number: "T-P6",
        name: "Purplesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A deep-stacked opponent Digimon (4 cards) so ＜De-Digivolve 3＞ has 3 cards to remove.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn dna_event() -> crate::Event {
        crate::LiveEvent::Digivolved {
            iid: 1,
            dna: true,
            from_trash: false,
            by_effect: false,
            levels: None,

            source_was_digimon: false,
        }
    }
    fn normal_event() -> crate::Event {
        crate::LiveEvent::Digivolved {
            iid: 1,
            dna: false,
            from_trash: false,
            by_effect: false,
            levels: None,

            source_was_digimon: false,
        }
    }

    // Regression: the named line "[Piedmon] + [Myotismon]" is live — Myotismon is a
    // Lv.5, so this pair can DNA into Boltboutamon ONLY through the named line (every colour
    // line needs two Lv.6s). Revert the 5th `DnaReq` + `dna_card_reqs` → rejected → this fails; and
    // a non-[Myotismon] partner stays rejected (the names are load-bearing).
    #[test]
    fn dna_named_line_piedmon_plus_myotismon() {
        static PIEDMON: CardDef = CardDef {
            number: "T-PIED",
            name: "ピエモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static MYOTISMON: CardDef = CardDef {
            number: "T-MYO",
            name: "ヴァンデモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static DEVIMON5: CardDef = CardDef {
            number: "T-DEV",
            name: "デビモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PIEDMON, &MYOTISMON, &DEVIMON5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-PIED"]));
        g.players[0].battle.push(inst(2, &["T-MYO"]));
        g.players[0].hand = vec!["EX8-064".into()];
        g.players[0].deck = vec!["T-PIED".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)), // decline the optional halves
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-064")),
            "[Piedmon] + [Myotismon] DNA-digivolves via the named line"
        );
        // Negative: a Lv.5 NOT named [Myotismon] does not satisfy any line.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 8;
        g2.memory = 5;
        g2.next_iid = 100;
        g2.players[0].battle.push(inst(1, &["T-PIED"]));
        g2.players[0].battle.push(inst(2, &["T-DEV"]));
        g2.players[0].hand = vec!["EX8-064".into()];
        g2.players[0].deck = vec!["T-PIED".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e2.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX8-064".to_string()),
            "a Lv.5 not named [Myotismon] is rejected (r={r2:?})"
        );
    }

    // Regression: brackets-only "[Myotismon]" is the §2-3-1-2 EXACT name — a
    // [VenomMyotismon] (whose name merely CONTAINS "Myotismon") must NOT fill the side. Revert
    // `DnaCardReq::Is` to `Contains` on this card → the pair fuses → this fails.
    #[test]
    fn dna_named_line_rejects_venom_myotismon() {
        static PIEDMON: CardDef = CardDef {
            number: "T-PIED",
            name: "ピエモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static VENOM: CardDef = CardDef {
            number: "T-VMYO",
            name: "ヴェノムヴァンデモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PIEDMON, &VENOM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-PIED"]));
        // A Lv.6 VenomMyotismon ALSO passes the purple×… colour lines? No — those need TWO Lv.6
        // colour matches: Piedmon(purple)+Venom(purple) fails every purple×{yellow,green} /
        // black×{yellow,green} pair, so only the named line is in question.
        g.players[0].battle.push(inst(2, &["T-VMYO"]));
        g.players[0].hand = vec!["EX8-064".into()];
        g.players[0].deck = vec!["T-PIED".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        // Drain any decisions so a WRONGLY-accepted fusion cannot hide behind a pending pick
        // (`committed()` on a stalled run is the pre-action state — a vacuous pass).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX8-064".to_string()),
            "[VenomMyotismon] does not satisfy the exact [Myotismon] side"
        );
    }

    // [When Digivolving] on a NORMAL (non-DNA) digivolve: ＜De-Digivolve 3＞ + -6000 to ALL opponent
    // Digimon; the "play from trash" half is NOT offered (dna:false). Revert-proof for the dna gate.
    #[test]
    fn de_digivolve_and_mass_debuff_no_trash_play_on_normal() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_UNDER, &NSO5]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-064"]));
        g.players[0].trash = vec!["T-NSO5".into()]; // an [NSo] trash Digimon — must NOT be offered on normal
        g.players[1].battle.push(inst(2, &["T-OPPU", "T-OPP"])); // opponent Digimon with a dv card
        g.players[1].battle.push(inst(3, &["T-OPP"])); // a second opponent Digimon (no dv cards)
        let answers = [Answer::Iids(vec![2])]; // ＜De-Digivolve＞ target = iid 2
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-064".into()),
            0,
            normal_event(),
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        assert!(matches!(
            when_digivolving(&ctx).expect("no pause"),
            crate::OutcomeData::ThenSequence { ops, .. }
                if matches!(&(ops.as_slice()), [crate::OpData::DeDigivolve { iid: expected_instance_0, max: 3 }] if expected_instance_0.eq(&ctx.game.test_reference(2)))
        ));
    }

    // [When Digivolving] on a DNA digivolve: the trash-play half IS offered; a cost-5 [NSo] trash
    // Digimon (≤10) is played free, a non-[NSo] trash card is never offered.
    #[test]
    fn dna_digivolve_offers_trash_play() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_UNDER, &NSO5, &PLAIN_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-064"]));
        // Trash: a non-[NSo] (index 0, never offered) + an [NSo] cost-5 (index 1, the sole candidate).
        g.players[0].trash = vec!["T-PLT".into(), "T-NSO5".into()];
        g.players[1].battle.push(inst(2, &["T-OPPU", "T-OPP"])); // one de-digivolvable opponent
        // ＜De-Digivolve＞ pick (iid 2), then the sum-capped trash pick (the [NSo] at matching-index 0).
        let answers = [Answer::Iids(vec![2]), Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-064".into()),
            0,
            dna_event(),
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        assert!(matches!(
            when_digivolving(&ctx).expect("no pause"),
            crate::OutcomeData::ThenSequence { ops, .. }
                if matches!(&(ops.as_slice()), [crate::OpData::DeDigivolve { iid: expected_instance_0, max: 3 }] if expected_instance_0.eq(&ctx.game.test_reference(2)))
        ));
    }

    // [All Turns][Once Per Turn]: when ANOTHER Digimon is deleted, trash the opponent's top security.
    // Revert-proof: a SELF deletion (iid == self) does NOT trigger.
    #[test]
    fn trashes_opp_security_on_other_deletion_not_self() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-064"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        // OTHER deletion (iid 9 ≠ self 1) → trash opponent (p1) top security.
        let answers: [Answer; 0] = [];
        let ctx_other = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-064".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    owner: 1,
                    iid: 9,
                    top: "T-FILL".into(),
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 1, 9, "T-FILL"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_other_deleted_trash_security(&ctx_other).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
                "trashes the opponent's top security, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
        // SELF deletion (iid 1 == self) → no-op (＜Once Per Turn＞ "OTHER Digimon" gate).
        let ctx_self = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-064".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    owner: 0,
                    iid: 1,
                    top: "EX8-064".into(),
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 1, "EX8-064"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        assert!(
            matches!(
                on_other_deleted_trash_security(&ctx_self).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a self-deletion does NOT trigger the on-other-deletion box"
        );
    }

    // Box coverage: effect[1] `[All Turns][OPT]` driven through `Engine` — the sibling
    // builds a `Ctx` by hand, so the box never executed inside a run. Boltboutamon (15000) deletes
    // a 7000 foe in battle and the reactor trashes the opponent's top security card.
    #[test]
    fn other_deletion_trashes_opp_security_through_engine() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-064"]));
        let mut foe = inst(20, &["T-OPP"]);
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the other Digimon was deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the reactor trashed the opponent's top security card"
        );
    }

    // ENGINE-DRIVEN (proves the `When::WhenDigivolving` binding, not just the handler fn): standard-
    // digivolve Boltboutamon onto a Lv.6 Purple source, and confirm the real trigger sweep fires
    // `when_digivolving` in the committed game — ＜De-Digivolve 3＞ shrinks the deep-stacked opponent's
    // stack and ALL opponent Digimon get -6000 DP for the turn. Deleting the `When::WhenDigivolving`
    // effect entry fails this test.
    #[test]
    fn engine_digivolve_de_digivolve3_and_mass_debuff() {
        let reg = Registry::new(vec![&CARD, &P6, &OPP, &OPP_UNDER, &OPP_TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P6"])); // the Lv.6 Purple dv source
        g.players[0].hand = vec!["EX8-064".into()];
        // A deep-stacked opponent Digimon (4 cards) — the ＜De-Digivolve 3＞ target. Every card being
        // peeled and the resulting top must be Lv > 3 (§16-12 stops ＜De-Digivolve＞ at a Lv≤3 top).
        // Base + resulting top = the 11000-DP T-OTOP so that after ＜De-Digivolve 3＞ + -6000 it
        // survives (11000 − 6000 = 5000 > 0) and stays observable. Top→bottom peel: L6, L5, L4.
        g.players[1]
            .battle
            .push(inst(2, &["T-OTOP", "T-OPPU", "T-OPP", "T-OTOP"]));
        // A second opponent Digimon (single card, base DP 7000) — also gets -6000.
        g.players[1].battle.push(inst(3, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // ＜De-Digivolve 3＞ pick = the deep-stacked opponent (iid 2).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // The DNA-only trash-play half is not offered on a normal digivolve; answer defensively.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-064")),
            "Boltboutamon digivolved onto the source"
        );
        // ＜De-Digivolve 3＞ removed the top 3 dv cards of iid 2 (4 → 1), leaving only the base T-OTOP.
        let de = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("iid 2 still on field");
        assert_eq!(
            de.stack(),
            vec!["T-OTOP".to_string()],
            "＜De-Digivolve 3＞ removed the top 3 digivolution cards, leaving the base"
        );
        // -6000 for the turn to ALL opponent Digimon. iid 2: 11000 (T-OTOP base) − 6000 = 5000.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000,
            "the ＜De-Digivolve＞'d opponent also took -6000 (11000 − 6000 = 5000)"
        );
        // iid 3: 7000 − 6000 = 1000 (unambiguous, no De-Digivolve interplay).
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            1000,
            "all opponent Digimon got -6000 DP for the turn (7000 − 6000 = 1000)"
        );
    }
}
