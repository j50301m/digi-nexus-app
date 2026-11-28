//! BT22-070 DarkTyrannomon (X Antibody)（ダークティラノモンX抗体） — Digimon / Purple·Green / Lv.4 / DP 6000 / play 6 /
//!   Champion / Virus / [Dinosaur]/[X Antibody].
//! Digivolve: Purple/Green Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Tyrannomon] in name w/o [X Antibody] trait:
//!     Cost 0.
//! [Effect]
//!   [When Digivolving] If [DarkTyrannomon] or [X Antibody] is in this Digimon's digivolution cards,
//!     delete 1 of your opponent's level 4 or lower Digimon.
//!   [When Attacking] This Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or
//!     the [Dinosaur] trait in the hand.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//!
//! References: Q1827, Q1829, Q1834, Q4929, §2-3-1-2.

use crate::card_query::catalog::bt22_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_070::ATK_GATE;
use crate::decision::prompt::catalog::bt22_070::ATK_PICK;
use crate::decision::prompt::catalog::bt22_070::DELETE_PICK;

/// "a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait" (the digivolve target).
fn tyrannomon_or_dinosaur(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_1.matches(&d)
            || crate::card_query::catalog::bt22_070::TRAIT_EXACT_1.matches(&d))
}

/// Whether `iid`'s DIGIVOLUTION cards (the under-cards) include one NAMED [DarkTyrannomon] or one
/// NAMED [X Antibody]. Both brackets are bare (JA 「進化元に「ダークティラノモン」/「X抗体」がある」, no
/// 「特徴に」), so §2-3-1-2 EXACT name applies to both — not `name_contains` (that is §2-3-1-3, which
/// the card face would have to spell as 「名称に…を含む」) and not the [X-Antibody] trait
/// (Q1827/Q1829/Q1834). So this card itself ("DarkTyrannomon (X Antibody)") does NOT satisfy it.
fn under_has_dt_or_xantibody(ctx: &Ctx, iid: Iid) -> bool {
    name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt22_070::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        iid,
        &crate::card_query::catalog::bt22_070::NAME_EXACT_2,
    )
}

/// `[When Digivolving]`: if a digivolution card is [DarkTyrannomon]/[X Antibody], delete 1 opponent
/// ≤Lv.4 Digimon.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !under_has_dt_or_xantibody(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[When Attacking]`: this Digimon may digivolve into a hand [Tyrannomon]/[Dinosaur] Digimon (whose
/// line accepts this source), paying the normal cost.
fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 0 },
        tyrannomon_or_dinosaur,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ATK_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &ATK_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 0 },
            requirements: crate::effect_evolution::catalog::bt22_070::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][OPT]` (`When::WhenWinningBattle`): gain 1 memory on a surviving battle win.
fn inherited_battle_delete_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// N10 pred: "Lv.4 … w/o [X Antibody] trait" — the level + NEGATIVE-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv4_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(4) && !crate::card_query::catalog::bt22_070::TRAIT_EXACT_2.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-070",
    name: "ダークティラノモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ティラノモン"),
        from_pred: Some(lv4_without_x_antibody),
        cost: 0,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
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
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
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
                "[When Digivolving] If [DarkTyrannomon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 of your opponent's level 4 or lower Digimon.",
                "【進化時】このデジモンの進化元に「ダークティラノモン」/「X抗体」があるなら、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】若此數碼寶貝的進化元中有「黑暗巨龍獸」/「X抗體」，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】若此数码宝贝的进化源中存在“黑暗巨龙兽”/“X抗体”，则消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in the hand.",
                "【アタック時】このデジモンを手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに進化できる。",
                "【攻擊時】此數碼寶貝可以進化成手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝进化成手牌中的名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_delete_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE_DT: CardDef = CardDef {
        number: "T-DT",
        name: "ダークティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under the old `name_contains` reading of BOTH halves: its name CONTAINS
    // "DarkTyrannomon" AND "X Antibody" (and it carries the [X-Antibody] trait), yet it is named
    // neither [DarkTyrannomon] nor [X Antibody] — §2-3-1-2 / Q1827 exclude it. It is also a legal
    // source for the special line ("Lv.4 w/[Tyrannomon] in name").
    static DT_X: CardDef = CardDef {
        number: "T-DTX",
        name: "ダークティラノモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    /// A legal SOURCE for the special line that is named neither [DarkTyrannomon] nor
    /// [X Antibody]: Lv.4, [Tyrannomon] in its name, and — — WITHOUT the
    /// [X-Antibody] trait, which the printed line excludes.
    static PLAIN_TYRANNO: CardDef = CardDef {
        number: "T-RT",
        name: "Redティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DINOSAUR],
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
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with a base DarkTyrannomon under it → delete 1 opponent ≤Lv.4 Digimon.
    #[test]
    fn digivolving_with_dt_under_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &BASE_DT, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        // Base DarkTyrannomon (Lv.4) source; the X line accepts it (Lv.4 [Tyrannomon]-name).
        g.players[0].battle.push(inst(1, &["T-DT"]));
        g.players[0].hand = vec!["BT22-070".into()];
        g.players[0].deck = vec!["T-DT".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ≤Lv.4 Digimon deleted"
        );
    }

    /// Digivolves this card onto a stack whose cards are `under` and reports whether the
    /// [When Digivolving] delete fired on the opponent's Lv.4.
    fn deleted_with_under(under: &[&str], extra: Vec<&'static CardDef>) -> bool {
        let mut defs: Vec<&'static CardDef> = vec![&CARD, &OPP4];
        defs.extend(extra);
        let reg = Registry::new(defs);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, under));
        g.players[0].hand = vec!["BT22-070".into()];
        g.players[0].deck = vec!["T-O4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        !e.committed().players[1].battle.iter().any(|i| i.iid == 10)
    }

    // §2-3-1-2 / Q1827: BOTH brackets are bare, so both are EXACT names. A digivolution card whose
    // name merely CONTAINS them (and which carries the [X-Antibody] trait) is not a match; a card
    // NAMED exactly "X Antibody" is.
    #[test]
    fn delete_needs_an_exactly_named_digivolution_card() {
        // The SOURCE's top is the plain [Tyrannomon]-name Lv.4 in both cases: the
        // special line excludes an [X-Antibody] source, so DT_X can no longer be the source itself
        // — it rides along as a digivolution card, which is what the gate reads anyway.
        assert!(
            !deleted_with_under(&["T-DTX", "T-RT"], vec![&DT_X, &PLAIN_TYRANNO]),
            "\"DarkTyrannomon (X Antibody)\" is neither a card NAMED [DarkTyrannomon] nor one \
             NAMED [X Antibody]"
        );
        assert!(
            deleted_with_under(
                &["T-XAB", "T-DTX", "T-RT"],
                vec![&DT_X, &X_ANTIBODY, &PLAIN_TYRANNO]
            ),
            "a card NAMED exactly \"X Antibody\" satisfies the bracket"
        );
    }

    // [When Attacking] (effect index 1): this Digimon may digivolve into a hand [Tyrannomon]-name
    // Digimon whose line accepts it.
    #[test]
    fn when_attacking_digivolves_into_hand_tyrannomon() {
        static NEXT_STAGE: CardDef = CardDef {
            number: "T-NEXT",
            name: "Nextティラノモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NEXT_STAGE, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-070"]));
        g.players[0].hand = vec!["T-NEXT".into()];
        g.players[1].security = vec!["T-O4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .and_then(|i| i.stack_top().cloned());
        assert_eq!(
            top.as_deref(),
            Some("T-NEXT"),
            "digivolved into the hand [Tyrannomon]-name target while attacking"
        );
    }

    // Inherited [All Turns][OPT] (effect index 2): winning a battle grants 1 memory.
    #[test]
    fn inherited_gains_memory_on_battle_win() {
        let reg = Registry::new(vec![&CARD, &BASE_DT, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        // A big attacker with BT22-070 buried (its inherited fires); a weaker suspended foe.
        g.players[0].battle.push(inst(1, &["BT22-070", "T-DT"]));
        let mut foe = inst(10, &["T-O4"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let before = g.memory;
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
            "foe deleted in battle"
        );
        assert_eq!(
            c.memory - before,
            1,
            "+1 memory from the inherited battle-win effect"
        );
    }
    /// The special line prints "w/o [X Antibody] trait", and the FIRST card that clause
    /// excludes is this one — same level, a [Tyrannomon] name, and it carries [X-Antibody] itself. It had been
    /// written as `DigivolveReq { name, level }` on the claim that no printed source would ever
    /// fall in the gap; a second copy of this very card always did.
    ///
    /// Both fixtures are off-colour/off-level for the printed line, so only the special line can
    /// accept them.
    #[test]
    fn its_own_x_antibody_form_cannot_use_the_no_x_antibody_line() {
        static PLAIN: CardDef = CardDef {
            number: "T-P394",
            name: "ダークティラノモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::DINOSAUR],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-070"])); // a second copy of THIS card
        g.players[0].battle.push(inst(2, &["T-P394"])); // the same shape without [X-Antibody]
        g.players[0].hand = vec!["BT22-070".into()];
        g.players[0].deck = vec!["T-P394".into(), "T-P394".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "the source WITHOUT the [X-Antibody] trait satisfies the special line"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "this card's own [X Antibody] form is exactly what \"w/o [X Antibody] trait\" excludes"
        );
    }
}
