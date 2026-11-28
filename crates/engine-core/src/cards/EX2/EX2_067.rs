//! EX2-067 Fire Ball（ファイアーボール） — Option / Red / play cost 2.
//! Effect: [Main] Delete 1 of your opponent's Digimon with 3000 DP or less. If an opponent's
//!         Digimon wasn't deleted by this effect, ＜Draw 2＞ (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Q&A:
//!   Q3353: the deletion is NOT "you may" — while an opponent Digimon with 3000 DP or less is in
//!          play you MUST choose one to delete (you can't decline to trigger the draw).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_067::DELETE_PICK;

fn main_delete_or_draw(ctx: &Ctx) -> RunResult {
    // "with 3000 DP or less" — the cap includes the BT9 M1 deletion-cap bonus provider.
    let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?;
    let p = ctx.controller;
    delete_or_else(ctx, target, move |_ctx| {
        // "If an opponent's Digimon wasn't deleted by this effect, ＜Draw 2＞."
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX2-067",
    name: "ファイアーボール",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's Digimon with 3000 DP or less. If an opponent's Digimon wasn't deleted by this effect, ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【メイン】DP3000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【主要】消滅對方1隻DP值3000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，《2抽》（從我方的卡組中抽取2張卡片）。",
                "【主要】消灭对方1只DP不高于3000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_or_draw(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete_or_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A red source so the §4-22 colour requirement for the red Option is met.
    static RED_SRC: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Main]: a ≤3000-DP opponent Digimon is deleted; no draw (a Digimon WAS deleted).
    #[test]
    fn main_deletes_small_digimon() {
        let reg = Registry::new(vec![&CARD, &WEAK, &RED_SRC]);
        let mut g = game();
        g.players[0].battle.push(inst(20, &["T-RED"])); // §4-22 red colour source
        g.players[1].battle.push(inst(10, &["T-WEAK"]));
        g.players[0].hand = vec!["EX2-067".into()];
        g.players[0].deck = vec!["T-WEAK".into(); 4];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 Digimon was deleted"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "no draw when a Digimon was deleted"
        );
    }

    // [Security] (effect index 1): checked off an opponent's attack, the same body runs from the
    // DEFENDER's seat — "your opponent's Digimon" is the attacking player's.
    #[test]
    fn security_deletes_small_digimon() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-BIG"])); // the attacker, out of the ≤3000 range
        g.players[1].battle.push(inst(11, &["T-WEAK"])); // the only in-range target
        g.players[0].security = vec!["EX2-067".into()];
        g.players[0].deck = vec!["T-WEAK".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤3000 Digimon was deleted by the [Security] effect"
        );
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "no draw when a Digimon was deleted"
        );
    }

    // [Security] with no in-range target → ＜Draw 2＞ instead.
    #[test]
    fn security_draws_when_no_target() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-BIG"]));
        g.players[0].security = vec!["EX2-067".into()];
        g.players[0].deck = vec!["T-BIG".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(
            e.committed().players[0].deck.len(),
            2,
            "＜Draw 2＞ when nothing was deleted"
        );
    }

    // (Q1814's family): the only ≤3000 opponent Digimon can't be deleted by effects — the
    // [Main] pick is still mandatory (Q3353), the deletion is prevented, and "wasn't deleted by this
    // effect" is read from the applied report ⇒ ＜Draw 2＞. (An Option's effect is still an effect:
    // `Immunity::DeletionByEffects` is source-agnostic.)
    #[test]
    fn main_draws_two_when_the_only_target_is_deletion_immune() {
        static IMMUNE_WEAK: CardDef = CardDef {
            number: "T-IMMWK",
            name: "Immuneweakmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE_WEAK, &WEAK, &RED_SRC]);
        let mut g = game();
        g.players[0].battle.push(inst(20, &["T-RED"])); // §4-22 red colour source
        g.players[1].battle.push(inst(10, &["T-IMMWK"])); // ≤3000 → eligible, but immune
        g.players[0].hand = vec!["EX2-067".into()];
        g.players[0].deck = vec!["T-WEAK".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])], // the mandatory delete pick — the immune ≤3000
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "chosen but not deleted ⇒ ＜Draw 2＞"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the two drawn cards are in hand"
        );
    }

    // [Main]: no in-range target (only a 7000-DP Digimon) → ＜Draw 2＞.
    #[test]
    fn main_draws_when_no_target_deleted() {
        let reg = Registry::new(vec![&CARD, &BIG, &RED_SRC]);
        let mut g = game();
        g.players[0].battle.push(inst(20, &["T-RED"])); // §4-22 red colour source
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        g.players[0].hand = vec!["EX2-067".into()];
        g.players[0].deck = vec!["T-BIG".into(); 4];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the big Digimon survives"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len(),
            2,
            "＜Draw 2＞ when nothing was deleted"
        );
    }
}
