//! BT20-102 Omnimon (X Antibody)（オメガモンX抗体） — Digimon / Blue·White·Red / Lv.7 / DP 16000 / play cost 16 / Mega /
//!   Vaccine / [Holy Warrior]·[X Antibody]·[Royal Knight]·[LIBERATOR].
//! Digivolve: Blue/Red Lv.6: Cost 6.
//! [Special Digivolution Condition] [Digivolve] [Omnimon]: Cost 2
//! [Effect]
//!   ＜Raid＞ ＜Piercing＞ ＜Blocker＞
//!   [On Play] [When Digivolving] If [Omnimon] or [X Antibody] is in this Digimon's digivolution cards,
//!     choose 1 of both players' Digimon and delete all other Digimon. Then, return 1 of your opponent's
//!     Digimon to the bottom of the deck.
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon may gain ＜Rush＞ for the turn and attack
//!     without suspending.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q4417 — the [End of Your Turn] effect: once you give a Digimon the ＜Rush＞/attack-without-
//!     suspending grant, you MUST use that Digimon to attack without suspending if it can.
//!   Q4418 — the [End of Your Turn] attack can be made even with a SUSPENDED Digimon (it attacks
//!     without suspending).
//!   Q4419 — two copies' [End of Your Turn] effects trigger together; only the first can attack (no new
//!     attack declaration during an attack).
//!   Q4725 — the part AFTER "Then" (return 1 opponent Digimon) runs EVEN IF the "if [Omnimon]/[X
//!     Antibody] in dvc" condition is NOT met.
//!   Q6018 — the "Then" part runs even if THIS card is removed from the battle area during the first
//!     part (an effect resolves fully even if its source leaves).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_102::EOT_GATE;
use crate::decision::prompt::catalog::bt20_102::EOT_PICK;
use crate::decision::prompt::catalog::bt20_102::OPP_KEEP_PROMPT;
use crate::decision::prompt::catalog::bt20_102::OWN_KEEP_PROMPT;
use crate::decision::prompt::catalog::bt20_102::RETURN_PROMPT;

/// `[On Play]`/`[When Digivolving]`: (a) IF [Omnimon]/[X Antibody] in dvc, choose 1 of each player's
/// Digimon, delete all others; (b) Q4725 ALWAYS return 1 opponent Digimon to the deck bottom.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let opp = 1 - p;
    let mut ops: Vec<Op> = Vec::new();

    // Q1827/Q1829/Q1834: exact names, not the X-Antibody trait.
    let cond_met =
        name_in_under_cards(
            ctx,
            me.clone(),
            &crate::card_query::catalog::bt20_102::NAME_EXACT_1,
        ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt20_102::NAME_EXACT_2);

    let mut kept: Vec<Iid> = Vec::new();
    if cond_met {
        // "choose 1 of both players' Digimon" — the controller picks 1 of THEIRS, the opponent picks 1
        // of THEIRS (BT8-019 chooser idiom). Either side with no Digimon keeps nothing.
        let own = ctx.all_digimons(Filter::your_digimon());
        if !own.is_empty()
            && let Some(k) = ctx
                .pick_from_iids_for_prompt(p, own, 1, 1, &OWN_KEEP_PROMPT)?
                .into_iter()
                .next()
        {
            kept.push(k);
        }
        let foes = ctx.all_digimons(Filter::opponent_digimon());
        if !foes.is_empty()
            && let Some(k) = ctx
                .pick_from_iids_for_prompt(opp, foes, 1, 1, &OPP_KEEP_PROMPT)?
                .into_iter()
                .next()
        {
            kept.push(k);
        }
        // "delete all other Digimon" — every battle-area Digimon (both sides) not in `kept`.
        let mut batch_targets = Vec::new();
        for iid in ctx.all_digimons(Filter::any_digimon()) {
            if !kept.contains(&iid) {
                batch_targets.push(iid);
            }
        }
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }

    if ops.is_empty() {
        return_one_opponent(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_one_opponent(ctx)
        }))
    }
}

fn return_one_opponent(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let return_cands = ctx.all_digimons(Filter::opponent_digimon());
    if !return_cands.is_empty() {
        // Mandatory pick of 1 (the wording is "return 1", not "you may").
        if let Some(target) = ctx
            .pick_from_iids_prompt(return_cands, 1, 1, &RETURN_PROMPT)?
            .first()
            .cloned()
        {
            ops.push(Op::ReturnToDeckBottom {
                iid: target,
                top: false,
            });
        }
    }

    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[End of Your Turn][OPT]`: 1 of your Digimon may gain ＜Rush＞ for the turn and attack without
/// suspending (Q4417 — must attack if able; Q4418 — even while suspended).
fn end_of_turn_rush_attack(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EOT_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &EOT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::GrantKeyword {
                targets: vec![target.clone()],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            }],
            move |_, _| {
                // Q4417/Q4418: attack if able, even while suspended; no second refusal.
                Ok(Outcome::Sequence(vec![Op::ForceAttack {
                    attacker: target,
                    end_of_turn: true,
                    suspend: false,
                    digimon_only: false,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-102",
    name: "オメガモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::White, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    // The printed standard "Blue/Red Lv.6 cost 6" line = §4-24 OR → two single-colour lines (a one-line
    // `&[Blue, Red]` would wrongly demand a source that is BOTH colours). Plus the [Special Digivolution
    // Condition] "[Omnimon]: Cost 2" name-exact line.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("オメガモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::LIBERATOR,
    ],
    properties: &[Property::Raid, Property::Piercing, Property::Blocker],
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
                "[On Play] [When Digivolving] If [Omnimon] or [X Antibody] is in this Digimon's digivolution cards, choose 1 of both players' Digimon and delete all other Digimon. Then, return 1 of your opponent's Digimon to the bottom of the deck.",
                "【登場時】【進化時】このデジモンの進化元に「オメガモン」/「X抗体」があるなら、お互いのデジモン1体ずつを選び、選んだデジモン以外のデジモン全てを消滅させる。その後、相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】若此數碼寶貝的進化元中有「奧米加獸」/「X抗體」，選擇雙方的數碼寶貝各1隻，消滅全數選擇以外的數碼寶貝。之後，將對方1隻的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】若此数码宝贝的进化源中存在“奥米加兽”/“X抗体”，则选择双方的各1只数码宝贝，消灭所有被选中的数码宝贝以外的数码宝贝。此后，将对方的1只数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon may gain ＜Rush＞ for the turn and attack without suspending.",
                "【自分のターン終了時】[ターンに1回]ターン終了まで、自分のデジモン1体は≪速攻≫を得て、そのデジモンでレストせずにアタックできる。",
                "【我方回合結束時】［每回合1次］在回合結束前，我方1隻數碼寶貝獲得《速攻》，該數碼寶貝可以不置為休息狀態進行攻擊。",
                "【我方的回合结束时】[每回合1次]直到回合结束为止，我方的1只数码宝贝可以获得《速攻》效果，且不将该数码宝贝转换为休息状态而进行攻击。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_rush_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.6 [Omnimon] source (satisfies BOTH the blue regular line AND the [Omnimon] name line).
    static OMNIMON6: CardDef = CardDef {
        number: "T-OMNI6",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    // A plain blue Lv.6 digivolve source that satisfies NEITHER bracket.
    static PLAIN6: CardDef = CardDef {
        number: "T-PLN6",
        name: "Plain6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_or_lines_alias_and_special() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody canonical hyphen trait"
        );
        // The face has no "(Rule) Name: Also treated as [X Antibody]" line (BT20-083 and EX5-070 do),
        // so this card is NOT a card named [X Antibody] — a bare [X Antibody] bracket must miss it.
        assert!(CARD.also_named.is_empty());
        assert!(!crate::test_name_is(&CARD, "X抗体"));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND digivolve line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 6)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 6)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("オメガモン") && r.cost == 2),
            "the [Omnimon]:2 special line"
        );
    }

    // [When Digivolving] with [Omnimon] in dvc: each player keeps 1, all other Digimon deleted, then
    // return 1 opponent Digimon to the deck bottom. REVERT-PROOF via Q4725 (the return always runs).
    #[test]
    fn digivolving_keeps_one_each_deletes_others_then_returns() {
        let reg = Registry::new(vec![&CARD, &OMNIMON6, &FOE, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // p0: the Omnimon digivolve source (iid 1) + another ally (iid 2 → deleted unless kept).
        g.players[0].battle.push(inst(1, &["T-OMNI6"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], false));
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        // p1: two foes (iid 10 kept, iid 11 deleted); iid 10 then returned to deck.
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // p0 keeps the Omnimon (iid 1); p1 keeps iid 10; the return picks the surviving foe.
                    if d.chooser == 0 && options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1]))
                    } else if options.contains(&10) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else if let Some(&first) = options.first() {
                        e.answer_choice(Answer::Iids(vec![first]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the kept Omnimon (this Digimon) survives"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other ally was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the non-kept foe was deleted"
        );
        // The kept foe (iid 10) was then returned to the deck bottom (so it's also gone from battle).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the kept foe was returned to the deck"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-FOE"),
            "the returned foe is in the deck"
        );
    }

    // Q4725: with NO [Omnimon]/[X Antibody] in dvc, the delete-all part is skipped but the return-1
    // STILL happens. REVERT-PROOF on the Q4725 path.
    #[test]
    fn return_runs_even_without_omnimon_in_dvc() {
        // PLAIN6 = a plain blue Lv.6 source (no [Omnimon] name, no [X-Antibody] trait) → "if" fails.
        let reg = Registry::new(vec![&CARD, &PLAIN6, &FOE, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7; // cost-6 digivolve leaves memory 1 → still p0's turn (no turn-flip / turn-start draw)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PLN6"], false)); // the digivolve source (no Omnimon)
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // an ally — must SURVIVE (no delete)
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // the foe → returned
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The "if" failed → no deletes: the ally survives.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "no delete-all (the 'if' failed) — ally survives"
        );
        // But the return-1 still ran (Q4725): the foe is gone from battle, in the deck.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Q4725: the opponent Digimon was still returned"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-FOE"),
            "the returned foe is in the deck"
        );
    }

    // THIS card buried as a digivolution card satisfies NEITHER bracket: its name is
    // "Omnimon (X Antibody)" (not [Omnimon], not [X Antibody]) and its face carries no
    // "(Rule) Name: Also treated as [X Antibody]" line, while its [X-Antibody] TRAIT is explicitly
    // ruled out by Q1827/Q1829/Q1834. So the delete-all must NOT fire.
    // Q5907 (EX11-053, Feb. 6 2026): EX11-053's [On Deletion] plays THIS card and puts EX11-053
    // into its digivolution cards — "is the 'if [Omnimon] or [X Antibody] is in this Digimon's
    // digivolution cards' condition met? A: Yes, it's met." It is met by the BURIED EX11-053,
    // which prints 〈ルール〉名称:「X抗体」としても扱う, NOT by this card's own name. That is the
    // whole reason removing this card's fabricated `also_named` is safe: the ruling still holds.
    #[test]
    fn buried_rule_name_alias_card_satisfies_the_x_antibody_bracket() {
        use crate::cards::card_ex11_053::CARD as OMEKAMON;
        let reg = Registry::new(vec![&CARD, &OMEKAMON, &PLAIN6, &FOE, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 30;
        // EX11-053 (name alias [X Antibody]) sits UNDER the plain Lv.6 source.
        g.players[0]
            .battle
            .push(inst(1, &["EX11-053", "T-PLN6"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // gate open ⇒ this one dies
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // The gate IS open here, so this is the "choose 1 to keep" pick: keep iid 1.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "Q5907: a buried (Rule) Name alias card satisfies [X Antibody] — the gate opened and \
             the unkept ally was deleted"
        );
    }

    #[test]
    fn buried_omnimon_x_satisfies_neither_bracket() {
        let reg = Registry::new(vec![&CARD, &PLAIN6, &FOE, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 30;
        // A copy of this very card sits UNDER the plain Lv.6 source.
        g.players[0]
            .battle
            .push(inst(1, &["BT20-102", "T-PLN6"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // must SURVIVE
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Only reachable if the gate WRONGLY opened: keep this card, so a mistakenly-open
                // gate really deletes the ally instead of stalling the run (a stall would leave
                // `committed()` on the pre-action state and silently "pass" this test).
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT20-102")),
            "the digivolve actually happened (otherwise the survival assertion below is vacuous)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "a buried \"Omnimon (X Antibody)\" is neither a card NAMED [Omnimon] nor one NAMED \
             [X Antibody] — no delete-all, the ally survives"
        );
    }

    // The other direction: a card NAMED exactly "X Antibody" (no [X-Antibody] trait) DOES satisfy it.
    #[test]
    fn x_antibody_named_under_card_fires_the_delete_all() {
        let reg = Registry::new(vec![&CARD, &PLAIN6, &X_ANTIBODY, &FOE, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-PLN6"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // must be DELETED (not the kept one)
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // the "choose 1 of yours to keep" pick: keep the digivolved card (iid 1), not the ally
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [X Antibody]-NAMED digivolution card satisfied the bracket → delete-all ran"
        );
    }

    // box #0 [On Play]: with no [Omnimon]/[X Antibody] in dvc (a plain play has none), the delete-all
    // part is skipped but the Q4725 return-1 still runs.
    #[test]
    fn on_play_returns_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Q4725: the opponent Digimon was returned even on a plain play"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-FOE"),
            "the returned foe is in the deck"
        );
    }

    // [End of Your Turn][OPT]: 1 of your Digimon gains ＜Rush＞ and attacks without suspending (Q4418 —
    // even a suspended Digimon can attack via this).
    #[test]
    fn eot_grants_rush_and_attacks_without_suspending() {
        let reg = Registry::new(vec![&CARD, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0; // a Pass with memory ≤0 hands the turn over → [End of Your Turn] fires
        g.next_iid = 30;
        // Omnimon (X Antibody) itself + a suspended ally (Q4418: it can still attack without suspending).
        g.players[0].battle.push(inst(1, &["BT20-102"], false));
        let mut ally = inst(2, &["T-ALLY"], true); // suspended
        ally.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(ally);
        g.players[1].battle.push(inst(10, &["T-FILL"], true)); // a suspended target
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // grant the suspended ally
                }
                DecisionKind::ChooseMode {
                    labels,
                    target_iids,
                    ..
                } => {
                    assert_eq!(labels.len(), 2, "no second refusal after granting Rush");
                    assert_eq!(target_iids, vec![None, Some(10)]);
                    let target = target_iids
                        .iter()
                        .position(|iid| *iid == Some(10))
                        .expect("suspended foe is legal");
                    e.answer_choice(Answer::Number(target as i32))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the [End of Your Turn] gate was offered");
        let c = e.committed();
        assert_eq!(r, StepResult::Idle);
        assert_eq!(c.turn, 1);
        assert_eq!(c.memory, -3);
        let attacks: Vec<_> = e
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::AttackDeclared {
                    attacker,
                    target,
                    switched: false,
                    ..
                } => Some((attacker.iid, target.as_ref().and_then(|t| t.iid))),
                _ => None,
            })
            .collect();
        assert_eq!(attacks, vec![(Some(2), Some(10))]);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended ally gained ＜Rush＞ and attacked the 2000-DP foe without suspending (Q4418), beating it"
        );
        // Q4418: it attacked WITHOUT suspending — the already-suspended ally stays suspended (it never
        // re-suspended to declare).
        let ally = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the granted ally survives");
        assert!(
            ally.suspended,
            "Q4418: the ally attacked without suspending (stayed as it was)"
        );
    }
    #[test]
    fn source_can_be_deleted_and_prevented_survivor_can_be_returned() {
        static PROTECTED: CardDef = CardDef {
            number: "T-PROTECTED",
            name: "Protected",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            effects: &[Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if let crate::LiveEvent::WouldLeave {
                            iid,
                            kind: LeaveKind::Deleted,
                            ..
                        } = ctx.event.clone()
                            && Some(iid) == ctx.self_iid.clone()
                        {
                            return Ok(crate::OutcomeData::Prevent(
                                crate::PendingReplacementData {
                                    cost_sequence: vec![],
                                    replace: crate::ReplaceData::PreventLeave,
                                },
                            ));
                        }
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNIMON6, &ALLY, &FOE, &FILLER, &PROTECTED]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.turn_count = 7;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-OMNI6"], false), inst(2, &["T-ALLY"], false)];
        g.players[0].hand = vec!["BT20-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle = vec![
            inst(10, &["T-FOE"], false),
            inst(11, &["T-PROTECTED"], false),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_return = false;
        for _ in 0..30 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    if d.prompt.label.as_ref() == Some(&RETURN_PROMPT) {
                        saw_return = true;
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        assert!(
                            e.game().players[0]
                                .trash
                                .iter()
                                .any(|card| card.number() == "BT20-102")
                        );
                        assert_eq!(options, vec![10, 11]);
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Iids(vec![11]))
                    } else if d.chooser == 0 {
                        e.answer_choice(Answer::Iids(vec![2]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_return);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![2]
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![10]
        );
        assert_eq!(c.players[1].deck, vec!["T-PROTECTED".to_string()]);
    }
}
