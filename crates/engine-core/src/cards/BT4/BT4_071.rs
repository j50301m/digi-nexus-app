//! BT4-071 Tankdramon（タンクドラモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Machine]/[D-Brigade], Virus.
//! Digivolve: cost 3 from a Lv.4 Black.
//! Effect: [Your Turn] When one of your other Digimon with [D-Brigade] in its type is deleted, reveal
//!         the top 2 cards of your deck. You may play 1 [Commandramon] among them without paying its
//!         memory cost. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[Your Turn]`: `game.turn() == controller`.
//!
//!
//! References: Q1222.

use crate::card_query::catalog::bt4_071 as query;
use crate::cards::prelude::*;

/// "1 [Commandramon]" — bare-bracket name reference (exact, alias-aware), Digimon only.
fn commandramon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_EXACT_1)
}

fn when_other_dbrigade_deleted(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && ctx.game.turn() == ctx.controller
            && m.facts
                .as_ref()
                .is_some_and(|f| f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_D_BRIGADE))
    }) {
        return Ok(Outcome::Nothing);
    }

    reveal_then_play_one(ctx, 2, RevealRest::DeckBottom, false, commandramon, |_| {
        Ok(Outcome::Sequence(Vec::new()))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT4-071",
    name: "タンクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::D_BRIGADE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When one of your other Digimon with [D-Brigade] in its type is deleted, reveal the top 2 cards of your deck. You may play 1 [Commandramon] among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【自分のターン】特徴に「D-ブリガード」を持つ他の自分のデジモンが消滅したとき、自分のデッキの上から2枚オープンする。その中の「コマンドラモン」1枚をコストを支払わずに登場できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【我方回合】我方其他擁有「D-旅團」特徵的數碼寶貝消滅時，從我方卡組最上面翻開2張卡片。其中1張「突擊龍獸」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
            "【我方的回合】当我方拥有“D-旅团”特征的其它数码宝贝被消灭时，翻开我方卡组最上方的2张卡牌。可以不支付费用登场其中的1张“突击龙兽”。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_other_dbrigade_deleted(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly [D-Brigade] Digimon that will be deleted in battle.
    static DBRIG: CardDef = CardDef {
        number: "T-DBR",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Commandramon]-named Digimon the reveal may play for free.
    static COMM: CardDef = CardDef {
        number: "T-COMM",
        name: "コマンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn] a friendly OTHER [D-Brigade] Digimon dies in battle → Tankdramon reveals 2 and
    // plays a revealed Commandramon for free.
    #[test]
    fn reacts_to_other_dbrigade_deletion() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &BIG, &FILLER, &COMM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT4-071"], false)); // surviving Tankdramon
        g.players[0].battle.push(stack_of(2, &["T-DBR"], false)); // friendly [D-Brigade] attacker (dies)
        g.players[1].battle.push(stack_of(3, &["T-BIG"], true)); // 8000 suspended → DBRIG dies
        // Top 2 = a Commandramon then a filler.
        g.players[0].deck = vec!["T-FIL".into(), "T-FIL".into(), "T-COMM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(3),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-COMM")),
            "the revealed Commandramon was played for free"
        );
    }

    // A non-[D-Brigade] friendly deletion does NOT trigger.
    #[test]
    fn non_dbrigade_deletion_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BIG, &COMM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT4-071"], false));
        g.players[0].battle.push(stack_of(2, &["T-FIL"], false)); // not [D-Brigade]
        g.players[1].battle.push(stack_of(3, &["T-BIG"], true));
        g.players[0].deck = vec!["T-FIL".into(), "T-COMM".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(3),
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no reveal — the dead card lacks [D-Brigade]"
        );
    }
}
