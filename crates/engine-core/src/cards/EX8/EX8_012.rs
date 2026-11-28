//! EX8-012 Growlmon (X Antibody)（グラウモンX抗体） — Digimon / Red·Purple / Lv.4 / DP 6000 / play 6 / Champion / Virus /
//!   [Dark Dragon]/[X Antibody].
//! Digivolve: Red/Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] [Growlmon]: Cost 0 (bare-bracket exact name).
//! [Effect]
//!   [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand. Then, if [Growlmon] or [X Antibody]
//!     is in this Digimon's digivolution cards, until the end of your opponent's turn, this Digimon
//!     gains "[On Deletion] You may play 1 card with [Guilmon] in its name from your trash without
//!     paying the cost."
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 1 memory.
//! [Security] (none)
//! Q&A:
//!   Q3875 — the inherited "when any of your opponent's Digimon are deleted" does NOT fire when an
//!           opponent Digimon AND the carrier of this inherited effect are deleted at the SAME timing
//!           (mirror of EX8-009 Q3874; the deletion sweep snapshots the reactor set before the batch).
//!
//! References: Q1827, §2-3-1-2.

use crate::card_query::catalog::ex8_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_012::GUILMON_PLAY_GATE;

/// A card with [Guilmon] in its name (§A7 alias-aware substring — includes "Guilmon (X Antibody)").
fn guilmon_in_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// Whether this Digimon's OWN digivolution cards (the under-stack, below the top) contain a card
/// NAMED [Growlmon] or NAMED [X Antibody] (both alias-aware).
///
/// BOTH brackets are bare, so both are §2-3-1-2 exact NAME references — Q1827 rules on this exact
/// "if [X] or [X Antibody] is in this Digimon's digivolution cards" wording that a card carrying the
/// [X-Antibody] TRAIT does NOT count; only a card whose NAME is [X Antibody] does.
fn self_dv_has_growlmon_or_x_antibody(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex8_012::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex8_012::NAME_EXACT_2)
}

/// `[When Digivolving]`: ＜Draw 1＞ + trash 1; then, if [Growlmon]/[X Antibody] in dv cards, grant self
/// the timed [On Deletion] body.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let trash = trash_one_in_hand(ctx)?;
            if trash.is_empty() {
                return grant_on_deletion_if_named_under(ctx);
            }
            Ok(Outcome::then_sequence(trash, |ctx, _applied| {
                grant_on_deletion_if_named_under(ctx)
            }))
        },
    ))
}

fn grant_on_deletion_if_named_under(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(if self_dv_has_growlmon_or_x_antibody(ctx) {
        Outcome::Sequence(vec![Op::GrantEffect {
            targets: vec![me],
            source: "EX8-012".to_string(),
            effect_idx: 2,
            expires: until_their_turn_end(ctx),
        }])
    } else {
        Outcome::Nothing
    })
}

/// GRANTED body (`ActiveAt::Granted`, `When::OnDeletion`): you may play 1 [Guilmon]-name card from
/// your trash for free.
fn granted_on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], guilmon_in_name, &GUILMON_PLAY_GATE)
}

/// Inherited `[Your Turn][Once Per Turn]` `When::OnAnyDeletion`: an OPPONENT field Digimon deleted on
/// your turn → gain 1 memory (Q3875).
fn inherited_gain_on_opp_deletion(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && ctx.game.turn() == ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-012",
    name: "グラウモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24: the printed Red/Purple Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Growlmon]: Cost 0 (bare-bracket exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("グラウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のデジモンが消滅したとき、メモリー+1。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，内存值+1。",
            ),
        },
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
                "[When Digivolving] ＜Draw 1＞ and trash 1 card in your hand. Then, if [Growlmon] or [X Antibody] is in this Digimon's digivolution cards, until the end of your opponent's turn, this Digimon gains \"[On Deletion] You may play 1 card with [Guilmon] in its name from your trash without paying the cost.\"",
                "【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。その後、このデジモンの進化元に「グラウモン」/「X抗体」があるなら、相手のターン終了まで、このデジモンは「【消滅時】自分のトラッシュから、名称に「ギルモン」を含むカード1枚をコストを支払わずに登場できる。」の効果を得る。",
                "【進化時】《1抽》、廢除我方手牌1張。之後，若此數碼寶貝的進化元中有「古拉獸」/「X抗體」，在對方回合結束前，此數碼寶貝獲得「【消滅時】從我方廢卡區中，1張名稱包含「基爾獸」的卡片不需耗費消耗值即可登場。」的效果。",
                "【进化时】《抽1张卡》，并丢弃我方的1张手牌。此后，若此数码宝贝的进化源中存在“古拉兽”/“X抗体”，则直到对方的回合结束为止，此数码宝贝获得“【消灭时】可以从我方的废弃区中，不支付费用登场1张名称中包含“基尔兽”的卡牌。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 card with [Guilmon] in its name from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、名称に「ギルモン」を含むカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張名稱包含「基爾獸」的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张名称中包含“基尔兽”的卡牌。",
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
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_gain_on_opp_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GROWLMON: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GUILMON: CardDef = CardDef {
        number: "T-GUI",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 base that is NOT named "Growlmon" but CARRIES the [X-Antibody] trait — the §2-3-1-2
    // NEGATIVE fixture: a trait carrier must NOT satisfy the [X Antibody] name bracket (Q1827).
    static XBASE: CardDef = CardDef {
        number: "T-XB",
        name: "Xbasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture.
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // A Lv.5 top so Growlmon-X's INHERITED [Your Turn] reactor is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Big enough to delete Growlmon-X (6000) in battle.
    static BIG_FOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // [When Digivolving] over a [Growlmon] base: draw 1, trash 1, and (since [Growlmon] is in dv cards)
    // grant self the [On Deletion] play-Guilmon body. Then delete this Digimon → it replays a
    // [Guilmon]-name card from the trash for free.
    #[test]
    fn digivolving_grants_on_deletion_play_guilmon() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &GUILMON, &FODDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GROW"])); // Red Lv.3 Growlmon base
        g.players[0].hand = vec!["EX8-012".into(), "T-FOD".into()]; // a card to trash
        g.players[0].deck = vec!["T-FOD".into(), "T-FOD".into()]; // a card to draw
        g.players[0].trash = vec!["T-GUI".into()]; // a Guilmon in the trash to replay
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // free special line
                // draw_one_then_trash_one asks which card to trash (a from-cards pick).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Growlmon-X is on the field; the granted [On Deletion] is INSTALLED (Op::GrantEffect pushes
        // to Instance::installed, keyed to this card at effect_idx 2).
        let gx = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX8-012"))
            .expect("Growlmon-X on field");
        assert!(
            gx.installed()
                .iter()
                .any(|ins| ins.source == "EX8-012" && ins.effect_idx == 2),
            "the [On Deletion] play-Guilmon body (effect_idx 2) was installed on self"
        );
    }

    #[test]
    fn empty_post_draw_hand_still_grants_named_under_body() {
        let reg = Registry::new(vec![&CARD, &GROWLMON]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GROW"]));
        g.players[0].hand = vec!["EX8-012".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)],
        );
        let gx = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX8-012"))
            .expect("Growlmon-X on field");
        assert!(
            gx.installed()
                .iter()
                .any(|ins| ins.source == "EX8-012" && ins.effect_idx == 2)
        );
    }

    // Box coverage: effect[2], the GRANTED `[On Deletion]` body — the sibling above only
    // asserts the grant was INSTALLED, so the body itself never ran. Here Growlmon-X digivolves
    // (installing the grant), then loses a declared battle to a 12000 defender and replays a
    // [Guilmon]-name card from the trash for free.
    #[test]
    fn granted_on_deletion_replays_guilmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &GUILMON, &FODDER, &BIG_FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GROW"])); // Red Lv.3 Growlmon base
        g.players[0].hand = vec!["EX8-012".into(), "T-FOD".into()];
        g.players[0].deck = vec!["T-FOD".into(), "T-FOD".into()];
        g.players[0].trash = vec!["T-GUI".into()];
        let mut foe = inst(10, &["T-BIG"]);
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(0),        // the [Growlmon] cost-0 special line
                Answer::Indices(vec![0]), // the "trash 1 card in your hand" pick
            ],
        );
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the [Guilmon] in the trash
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Growlmon-X lost the battle and was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUI")),
            "the granted [On Deletion] replayed the [Guilmon] from the trash"
        );
    }

    // Box coverage: effect[1], the inherited `[Your Turn][OPT]` — an OPPONENT Digimon
    // deleted in battle on your turn gains 1 memory; on the OPPONENT's turn it must not fire.
    #[test]
    fn inherited_gains_memory_on_opp_deletion() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["EX8-012", "T-TOP"])]; // buried → inherited box live
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle = vec![foe];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted in battle"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before + 1,
            "the inherited [Your Turn] box gained 1 memory"
        );
    }

    /// Drive the `[When Digivolving]` body directly over a stack of `[under, EX8-012]` and return
    /// whether the timed `[On Deletion]` play-Guilmon body (effect_idx 2) was granted.
    fn granted_over_under_card(reg: &Registry, under: &str) -> bool {
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &[under, "EX8-012"]));
        g.players[0].hand = vec!["T-FOD".into()]; // a card to trash for the ＜Draw 1＞ half
        g.players[0].deck = vec!["T-FOD".into(), "T-FOD".into()]; // a card to draw
        // The trash-1 pick (a from-cards pick) chooses index 0.
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            reg,
            Some(1),
            Some("EX8-012".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        // Step 1 is the draw; the grant rides the continuation with the trash pick.
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        let after_draw = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause in trash step");
        let grant = match after_draw {
            crate::OutcomeData::ThenSequence { then, .. } => then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
            )
            .expect("no pause in grant step"),
            direct @ crate::OutcomeData::Sequence(_) | direct @ crate::OutcomeData::Nothing => {
                direct
            }
            other => panic!("expected trash then grant or direct empty-trash grant, got {other:?}"),
        };
        match grant {
            crate::OutcomeData::Sequence(ops) => ops.iter().any(|o| {
                matches!(
                    o,
                    crate::OpData::GrantEffect { effect_idx: 2, source, .. } if source == "EX8-012"
                )
            }),
            crate::OutcomeData::Nothing => false,
            other => panic!("expected grant ops, got {other:?}"),
        }
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (and which carries no
    // [X-Antibody] trait) satisfies the bracket → the timed [On Deletion] body is granted.
    #[test]
    fn x_antibody_named_under_card_grants_on_deletion() {
        let reg = Registry::new(vec![&CARD, &XA_NAMED, &GUILMON, &FODDER]);
        assert!(
            granted_over_under_card(&reg, "T-XANAME"),
            "a card NAMED [X Antibody] satisfies the bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [Growlmon] nor [X Antibody]) does NOT satisfy the bracket → no grant.
    #[test]
    fn x_antibody_trait_only_under_card_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &XBASE, &GUILMON, &FODDER]);
        assert!(
            !granted_over_under_card(&reg, "T-XB"),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
    }

    // REVERT-PROOF: over a PLAIN Lv.3 base (no [Growlmon] name / [X Antibody] trait in dv cards), the
    // grant must NOT happen (draw+trash still runs).
    #[test]
    fn no_grant_without_growlmon_or_x_antibody_in_dv() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &FODDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P3"])); // Red Lv.3, NOT Growlmon, no X Antibody
        g.players[0].hand = vec!["EX8-012".into(), "T-FOD".into()];
        g.players[0].deck = vec!["T-FOD".into(), "T-FOD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let gx = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX8-012"))
            .expect("Growlmon-X on field");
        assert!(
            !gx.installed()
                .iter()
                .any(|ins| ins.source == "EX8-012" && ins.effect_idx == 2),
            "no grant without [Growlmon]/[X Antibody] in dv cards"
        );
    }
}
