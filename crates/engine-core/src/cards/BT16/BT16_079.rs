//! BT16-079 Cherubimon (X Antibody)（ケルビモンX抗体） — Digimon / Purple·Green / Lv.6 / DP 13000 / play 13 / Mega /
//!   Vaccine / [Cherub]/[X Antibody].
//! Digivolve: Purple/Green Lv.5: Cost 5.
//! Special Digivolution Condition: [Digivolve] [Cherubimon]: Cost 2.
//! Effect: ＜Alliance＞
//!         [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 4 or lower yellow
//!           or green Digimon card from your hand or trash without paying the cost.
//!         [End of Your Turn] [Once Per Turn] If [Cherubimon] or [X Antibody] is in this Digimon's
//!           digivolution cards, you may delete 1 of your opponent's level 4 or lower Digimon. For each
//!           of your other Digimon, add 1 to this effect's choosable levels.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[1] `[End of Your Turn][OPT]` GATED on "a card NAMED [Cherubimon] (alias-aware) or NAMED
//!   [X Antibody] in THIS Digimon's digivolution cards" (both §2-3-1-2 exact name references —
//!   Q1827/Q1834: the [X Antibody] TRAIT does not count): you MAY delete 1 opponent Digimon whose level ≤
//!   (4 + the number of your OTHER field Digimon) — the BT11-032 dynamic-cap idiom. Labeled yes/no gate
//!   then a labeled level-capped pick.
//!
//! References: §16-24, §2-3-1-3, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_079::DELETE_GATE;
use crate::decision::prompt::catalog::bt16_079::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_079::PLAY_GATE;

/// "level 4 or lower yellow or green Digimon" — the hand/trash play target.
fn le4_yellow_or_green(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (d.printed_colors().contains(&Color::Yellow)
            || d.printed_colors().contains(&Color::Green))
}

/// Whether `iid`'s digivolution cards (below the top) satisfy "[Cherubimon] or [X Antibody]": a card
/// NAMED [Cherubimon] (alias-aware) or NAMED [X Antibody] (BT9-109). Both brackets are §2-3-1-2 exact
/// name references — Q1827/Q1834 answer this exact idiom with "having a card with [X Antibody] in its
/// traits doesn't count", so an X-Antibody-TRAIT material does NOT satisfy it.
fn cherubimon_or_x_antibody_under(ctx: &Ctx, iid: Iid) -> bool {
    name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt16_079::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        iid,
        &crate::card_query::catalog::bt16_079::NAME_EXACT_2,
    )
}

fn play_yellow_green(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        le4_yellow_or_green,
        &PLAY_GATE,
    )
}

/// The controller's OTHER field Digimon count (excluding `host`) — the dynamic level-cap bonus.
fn other_digimon_count(ctx: &Ctx, host: Iid) -> u8 {
    ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
        .len() as u8
}

fn end_of_turn_delete(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !cherubimon_or_x_antibody_under(ctx, me.clone()) {
        return Ok(Outcome::Nothing); // "If [Cherubimon] or [X Antibody] is in digivolution cards"
    }
    // "level 4 or lower" + "+1 to the choosable level for each of your OTHER Digimon".
    let cap = 4u8.saturating_add(other_digimon_count(ctx, me));
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(cap));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-079",
    name: "ケルビモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Cherubimon]: Cost 2 (bare-bracket name line).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ケルビモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CHERUB, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 4 or lower yellow or green Digimon card from your hand or trash without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]自分の手札/トラッシュから、黄/緑のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，1張黃色/綠色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌/废弃区中，不支付费用登场1张等级不高于Lv.4的黄色/绿色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If [Cherubimon] or [X Antibody] is in this Digimon's digivolution cards, you may delete 1 of your opponent's level 4 or lower Digimon. For each of your other Digimon, add 1 to this effect's choosable levels.",
                "【自分のターン終了時】[ターンに1回]このデジモンの進化元に「ケルビモン」/「X抗体」があるなら、Lv.4以下の相手のデジモン1体を消滅できる。他の自分のデジモン1体ごとに、この効果で選べるLv.+1。",
                "【我方回合結束時】［每回合1次］若此數碼寶貝的進化元中有「基路比獸」/「X抗體」，可以消滅對方1隻Lv.4以下的數碼寶貝。我方每有1隻其他的數碼寶貝，使用此效果可以選擇的Lv.+1。",
                "【我方的回合结束时】[每回合1次]若此数码宝贝的进化源中存在“智天使兽”/“X抗体”，则可以消灭对方1只等级不高于Lv.4的数码宝贝。我方的场上每存在1只其它数码宝贝，通过此效果可以选择的Lv.数值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play_yellow_green(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static CHERUB5: CardDef = CardDef {
        number: "T-CH5",
        name: "ケルビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT5: CardDef = CardDef {
        number: "T-XT5",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: play a ≤Lv4 green Digimon from hand for free.
    #[test]
    fn when_digivolving_plays_green_le4() {
        let reg = Registry::new(vec![&CARD, &SRC5, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT16-079".into(), "T-G4".into()];
        g.players[0].deck = vec!["T-FIL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Play Cherubimon X by paying its cost (just to fire On Play-less; use Digivolve instead).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G4")),
            "the ≤Lv4 green Digimon was played for free"
        );
    }

    // [End of Your Turn]: with [Cherubimon] under + 1 other own Digimon, the level cap = 5, so a Lv.5
    // opponent Digimon can be deleted.
    #[test]
    fn eot_delete_with_dynamic_cap() {
        let reg = Registry::new(vec![&CARD, &CHERUB5, &FILLER, &FOE5]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] window for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-signed: memory on the opponent's side → the turn ends on AdvancePhase
        g.next_iid = 30;
        // Cherubimon X over [Cherubimon] (Lv.5) → has [Cherubimon] in digivolution cards.
        g.players[0].battle.push(inst(1, &["T-CH5", "BT16-079"]));
        // 1 OTHER own Digimon → cap = 4 + 1 = 5.
        g.players[0].battle.push(inst(2, &["T-FIL"]));
        g.players[1].battle.push(inst(10, &["T-F5"])); // Lv.5 opp — deletable at cap 5
        let mut e = Engine::new(g, &reg);
        // AdvancePhase from Main hands the turn over → fires p0's [End of Your Turn] box.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opp was deleted (cap 5)"
        );
    }

    // §2-3-1-2 / Q1827: the [X Antibody] Option (a NAME match, no trait) satisfies the gate.
    #[test]
    fn eot_delete_with_named_x_antibody_under() {
        let reg = Registry::new(vec![&CARD, &XAB_OPTION, &FILLER, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        // Cherubimon X over the [X Antibody] Option → the bracket's NAME is in the digivolution cards.
        g.players[0].battle.push(inst(1, &["T-XAB", "BT16-079"]));
        g.players[0].battle.push(inst(2, &["T-FIL"])); // cap = 4 + 1 = 5
        g.players[1].battle.push(inst(10, &["T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "a card NAMED [X Antibody] under the top → the gate holds"
        );
    }

    // Q1827/Q1834: an under-card with only the [X-Antibody] TRAIT does NOT satisfy the gate, so the
    // [End of Your Turn] box never offers its delete.
    #[test]
    fn eot_delete_skipped_for_x_antibody_trait_only_under() {
        let reg = Registry::new(vec![&CARD, &XTRAIT5, &FILLER, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        // Cherubimon X over a Lv.5 whose only claim is the [X-Antibody] TRAIT (name "Traitmon").
        g.players[0].battle.push(inst(1, &["T-XT5", "BT16-079"]));
        g.players[0].battle.push(inst(2, &["T-FIL"]));
        g.players[1].battle.push(inst(10, &["T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_delete_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.as_ref();
            if label == Some(&DELETE_GATE) || label == Some(&DELETE_PICK) {
                saw_delete_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !saw_delete_gate,
            "the [End of Your Turn] delete was never offered"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → no delete"
        );
        assert_eq!(
            c.turn, 1,
            "the turn did hand over (the window really opened)"
        );
    }

    // X-Antibody trait + [Cherubimon] alias + ＜Alliance＞.
    #[test]
    fn trait_alias_and_alliance() {
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        // The printed face carries no 〈ルール〉名称:「Cherubimon」としても扱う line, so the
        // "(X Antibody)" suffix does NOT make this card also named [Cherubimon] — §2-3-1-4 covers
        // only ACE. The two reads stay split, which is exactly why this card's own special
        // digivolution line has to exclude the X-Antibody form by TRAIT: a name-CONTAINS
        // read still catches it.
        assert!(!crate::test_name_is(&CARD, "ケルビモン"));
        assert!(crate::test_name_contains(&CARD, "ケルビモン"));
        assert!(
            CARD.properties.contains(&Property::Alliance),
            "printed ＜Alliance＞"
        );
    }
}
