//! EX3-056 Guilmon（ギルモン） — digimon / purple·red / Lv.3 / DP 3000 / play 4 / Rookie / Virus / [Reptile].
//! Digivolve: colors purple; cost 1; level 2.
//! Effect: [特殊進化] 〔進化〕「ギギモン」から0
//! 【消滅時】DP3000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、お互いのデッキを上から2枚破棄する。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_056::DELETE_PROMPT;

/// `[On Deletion]`: delete 1 opponent ≤3000-DP Digimon; if this effect did not ACTUALLY delete (no
/// candidate, or the chosen one survived), trash the top 2 of BOTH players' decks.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    let target = if cands.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &DELETE_PROMPT)?
            .first()
            .cloned()
    };
    let me = ctx.controller;
    delete_or_else(ctx, target, move |_ctx| {
        // "If no Digimon is deleted by this effect" → trash the top 2 of BOTH players' decks.
        Ok(Outcome::Sequence(vec![
            Op::TrashTopDeck { player: me, n: 2 },
            Op::TrashTopDeck {
                player: 1 - me,
                n: 2,
            },
        ]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-056",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("ギギモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Delete 1 of your opponent's Digimon with 3000 DP or less. If no Digimon is deleted by this effect, trash the top 2 cards of both players' decks.",
            "【消滅時】DP3000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、お互いのデッキを上から2枚破棄する。",
            "【消滅時】消滅對方1隻DP值3000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，從雙方卡組最上面廢除2張卡片。",
            "【消灭时】消灭对方1只DP不高于3000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，丢弃双方卡组最上方的2张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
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
        dp: CardNumber::new(3000), // ≤ 3000 → a delete candidate
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big attacker that deletes suspended Guilmon (DP 3000) in battle to fire [On Deletion].
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000), // > 3000 → itself never a ≤3000 delete candidate
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Deletion]: Guilmon (p0) is deleted in battle on p1's turn; a ≤3000-DP p1 Digimon exists →
    // delete it (no deck-mill).
    #[test]
    fn on_deletion_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &WEAK, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks and deletes p0's Guilmon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-056"], true)); // Guilmon suspended ⇒ attackable
        g.players[0].deck = vec!["T-WEAK".into(); 3];
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 9000 attacker
        g.players[1].battle.push(inst(11, &["T-WEAK"], false)); // ≤3000 delete target
        g.players[1].deck = vec!["T-WEAK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Guilmon deleted in battle"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤3000 opponent was deleted"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "no deck-mill (a Digimon was deleted)"
        );
        assert_eq!(
            c.players[1].deck.len(),
            3,
            "no deck-mill (a Digimon was deleted)"
        );
    }

    // (Q3302's family): the only ≤3000-DP opponent Digimon can't be deleted by effects —
    // the [On Deletion] pick is still mandatory, the deletion is prevented, and "no Digimon is
    // deleted by this effect" is read from the applied report ⇒ both decks lose their top 2.
    #[test]
    fn on_deletion_mills_both_decks_when_the_only_target_is_deletion_immune() {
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
        let reg = Registry::new(vec![&CARD, &WEAK, &IMMUNE_WEAK, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-056"], true)); // Guilmon suspended ⇒ attackable
        g.players[0].deck = vec!["T-WEAK".into(); 5];
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 9000 attacker
        g.players[1].battle.push(inst(11, &["T-IMMWK"], false)); // ≤3000 → eligible, but immune
        g.players[1].deck = vec!["T-WEAK".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[Answer::Iids(vec![11])], // p0's mandatory delete pick — the immune ≤3000
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Guilmon deleted in battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the immune target survives"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "chosen but not deleted ⇒ own deck milled by 2"
        );
        assert_eq!(
            c.players[1].deck.len(),
            3,
            "chosen but not deleted ⇒ opponent deck milled by 2"
        );
    }

    // [On Deletion] with NO ≤3000-DP opponent Digimon → "no Digimon is deleted" → trash top 2 of both decks.
    #[test]
    fn on_deletion_no_target_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-056"], true)); // Guilmon suspended
        g.players[0].deck = vec!["T-WEAK".into(); 5];
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 9000 attacker — the only p1 Digimon (>3000)
        g.players[1].deck = vec!["T-WEAK".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Guilmon deleted in battle"
        );
        // No ≤3000 opponent → "no Digimon is deleted" → trash top 2 of BOTH decks.
        assert_eq!(c.players[0].deck.len(), 3, "own deck milled by 2");
        assert_eq!(c.players[1].deck.len(), 3, "opponent deck milled by 2");
    }
}
