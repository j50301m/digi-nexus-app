//! EX5-053 Baihumon ACE（バイフーモンACE） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play 7 / Mega / Data /
//!   [Holy Beast]·[Four Sovereigns].
//! Digivolve: Black·Yellow Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5
//!   w/[Deva] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [Opponent's Turn] [Once Per Turn] When your security is checked, if that card is a Digimon card
//!     with the [Deva] trait, play it without battling and without paying the cost.
//!   [On Deletion] Delete 1 of your opponent's highest play cost Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3644: the [Opponent's Turn] box triggers on the REVEALED security card being a [Deva] Digimon —
//!     NOT on the attacker having the [Deva] trait.
//!   Q3645: "play it" is MANDATORY once the revealed card qualifies — the defender CANNOT decline to
//!     keep the §13-1-8-3 battle instead.
//!
//! - ＜Overflow (-4)＞ (§4-19 ACE, from the JA 「[特別ルール] ≪オーバーフロー《-4》≫」 line; the EN dump
//!   systematically drops the [Special Rule] line for every ACE — JA authoritative).
//!
//! - digivolve: printed "Black·Yellow Lv.5 cost 4" = §4-24 OR → TWO single-colour lines; the special
//!   "Lv.5 w/[Deva]" trait line = cost 3.
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_053::HIGHEST_COST_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX5-053");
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

/// `[Opponent's Turn][Once Per Turn]` "When your security is checked, if that card is a [Deva]
/// Digimon, play it without battling and without paying the cost." (NEW-1 owner-side reactor.)
fn security_check_play_deva(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn] — the defender's own security is checked on the opponent's turn.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::OwnSecurityCardChecked { card, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // Q3644: gate on the REVEALED card being a [Deva] Digimon (not the attacker's trait).
    let is_deva_digimon = ctx.registry.get(card).is_some_and(|d| {
        d.printed_card_type() == CardType::Digimon
            && crate::card_query::catalog::ex5_053::TRAIT_EXACT_1.matches(&d)
    });
    if !is_deva_digimon {
        return Ok(Outcome::Nothing);
    }
    // Q3645: "play it" is mandatory — no yes/no gate. The reused security marker op is interpreted by
    // the check window's pending runner (play the checked card to this player's field, no battle).
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

/// `[On Deletion]` "Delete 1 of your opponent's highest play cost Digimon."
fn on_deletion_delete_highest_cost(ctx: &Ctx) -> RunResult {
    delete_one_highest_opponent(
        ctx,
        |ctx, i| ctx.game.effective_play_cost(ctx.registry, &i),
        &HIGHEST_COST_PICK,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX5-053",
    name: "バイフーモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Black·Yellow Lv.5 cost 4" = §4-24 OR → two single-colour lines.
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
        // [Special Digivolution Condition] Lv.5 w/[Deva] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["デーヴァ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
    also_named: &["バイフーモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's highest play cost Digimon.",
                "【消滅時】最も登場コストの高い相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻登場消耗值最高的數碼寶貝。《數據溢位《-4》》（若從戰鬥區或卡片下面被送到其他的區域時，記憶體-4）",
                "【消灭时】消灭对方1只登场费用最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When your security is checked, if that card is a Digimon card with the [Deva] trait, play it without battling and without paying the cost.",
                "【相手のターン】［ターンに1回］自分のセキュリティがチェックされたとき、そのカードが特徴に「デーヴァ」を持つデジモンカードなら、バトルを行わず、そのカードをコストを支払わずに登場させる。",
                "【對方回合】［每回合1次］自己的安全區被確認時，若該卡片是擁有「十二神將」特徵的數碼寶貝卡，不進行對戰，該張卡片不需耗費消耗值即可登場。",
                "【对方的回合】[每回合1次]当我方的安防卡牌被判定时，若该卡牌为拥有“十二神将”特征的数码宝贝卡牌，则不进行战斗，不支付费用登场该卡牌。",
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
        Effect::new(
            When::WhenOwnSecurityChecked,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| security_check_play_deva(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_delete_highest_cost(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A vanilla [Deva] Ultimate — the revealed security card Baihumon plays without battling.
    static DEVA: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    // A non-Deva security Digimon (2000 DP) the attacker beats in a normal §13-1-8-3 battle.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The p1 attacker (checks p0's security).
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that deletes iid 1 (Baihumon) to drive its [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FLOW",
        name: "FoeLow",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-FHIGH",
        name: "FoeHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drain(e: &mut Engine, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        r
    }

    // A trait-less Black Lv.5 body: it matches ONLY the printed Black Lv.5 line.
    static PLAIN5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, Baihumon ACE
    // digivolves out of hand onto the Lv.5 source for free. The security card is a NON-[Deva]
    // Digimon, so the security-check reactor stays silent.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &PLAIN, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"])); // the Black Lv.5 blast source
        g.players[0].hand = vec!["EX5-053".into()];
        g.players[0].security = vec!["T-PLAIN".into()]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-ATK"])); // the attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX5-053"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // NEW-1 core: on the opponent's turn, the checked [Deva] Digimon is PLAYED to Baihumon's owner's
    // field "without battling" (not trashed, no §13-1-8-3 battle). Revert-proof: without the
    // owner-side checked-card pending the Deva card would battle then trash.
    #[test]
    fn checked_deva_digimon_is_played_without_battling() {
        let reg = Registry::new(vec![&CARD, &DEVA, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p0's security is being checked
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // p1's turn: memory on p1's side
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-053"])); // Baihumon on the defender's field
        g.players[0].security = vec![SecCard::down("T-DEVA".into())]; // top = only security card
        g.players[1].battle.push(inst(2, &["T-ATK"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let r = drain(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The [Deva] Digimon is now on the DEFENDER's (p0) field, played for free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-DEVA")),
            "the checked [Deva] Digimon was played to the owner's field"
        );
        // It was NOT trashed (§13-1-8-4 suppressed).
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DEVA".to_string()),
            "the checked card was not trashed"
        );
        // No §13-1-8-3 battle happened → the 9000 attacker is untouched (it survives regardless here,
        // but the security card never fought it).
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the attacker is unaffected (no security-Digimon battle)"
        );
    }

    // A checked NON-Deva Digimon does NOT trigger Baihumon: it is a normal Security Digimon (loses the
    // §13-1-8-3 battle to the 9000 attacker) and is trashed, never played to the field.
    #[test]
    fn checked_non_deva_is_not_played() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-053"]));
        g.players[0].security = vec![SecCard::down("T-PLAIN".into())];
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let r = drain(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-PLAIN")),
            "a non-[Deva] card is NOT played to the field"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the non-[Deva] Security Digimon was trashed (§13-1-8-4)"
        );
    }

    // [On Deletion]: deleting Baihumon deletes 1 of the opponent's HIGHEST play-cost Digimon (12 > 4).
    #[test]
    fn on_deletion_deletes_highest_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FOE_LOW, &FOE_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-053"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-FLOW"])); // cost 4
        g.players[1].battle.push(inst(11, &["T-FHIGH"])); // cost 12 (highest)
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        let r = drain(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the highest play-cost (12) opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lower play-cost (4) opponent Digimon stays"
        );
    }

    // Q1774 at the OTHER security marker site: the checked [Deva] card has already left the
    // stack, so a play lock puts it in the trash (§13-1-8-4) instead of on the field.
    #[test]
    fn a_play_lock_trashes_the_checked_deva_instead_of_playing_it() {
        let reg = Registry::new(vec![&CARD, &DEVA, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: p0 can't effect-play a Digimon
        g.players[0].battle.push(inst(1, &["EX5-053"]));
        g.players[0].security = vec![SecCard::down("T-DEVA".into())];
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let r = drain(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-DEVA")),
            "the lock kept the checked card off the field"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-DEVA".to_string()],
            "Q1774: a checked card the lock bars is placed in the trash"
        );
    }

    /// The same marker, with a continuation reading what it reported. EX5-053 is the only shipped
    /// card on this sweep and its box ends at the marker, so the report has no reader in the card
    /// pool — this reactor is one, and it is what says the marker forwards the play's own result
    /// instead of announcing a play that did not happen.
    static REPORT_READER: CardDef = CardDef {
        number: "T-OBS",
        name: "Observermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::WhenOwnSecurityChecked,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlayThisSecurityCard],
                        |ctx, applied| {
                            Ok(if applied.took_effect(0) {
                                crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 1,
                                }])
                            } else {
                                crate::OutcomeData::Nothing
                            })
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn the_security_play_marker_reports_the_play_it_really_made() {
        for (locked, want_memory, label) in [
            (false, -2, "the play happened, so the continuation runs"),
            (true, -3, "the lock barred it, so the continuation does not"),
        ] {
            let reg = Registry::new(vec![&CARD, &DEVA, &ATK, &REPORT_READER]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = -3;
            g.next_iid = 40;
            if locked {
                g.cant_play_digimon_by_effect = Some(0);
            }
            g.players[0].battle.push(inst(1, &["T-OBS"]));
            g.players[0].security = vec![SecCard::down("T-DEVA".into())];
            g.players[1].battle.push(inst(2, &["T-ATK"]));
            let mut e = Engine::new(g, &reg);
            let r = e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            });
            let r = drain(&mut e, r);
            assert_eq!(r, StepResult::Idle, "{label}");
            assert_eq!(e.committed().memory, want_memory, "{label}");
        }
    }
}
