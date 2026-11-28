//! EX3-057 Growlmon（グラウモン） — digimon / purple·red / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Dark Dragon].
//! Digivolve: colors purple; cost 3; level 3.
//! Effect: [特殊進化] 〔進化〕『名称に「ギルモン」を含む』から2
//! 【進化時】DP3000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、お互いのデッキを上から2枚破棄する。
//! Inherited: 【アタック時】［ターンに1回］他の自分のデジモン1体を消滅させることで、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）を得る。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_057::COST_GATE;
use crate::decision::prompt::catalog::ex3_057::COST_PICK;
use crate::decision::prompt::catalog::ex3_057::DELETE_PROMPT;

/// `[When Digivolving]`: delete 1 opponent Digimon ≤3000 DP; else trash top 2 of both decks.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    let target = match cands.is_empty() {
        true => None,
        false => ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PROMPT)?
            .first()
            .cloned(),
    };
    let me = ctx.controller;
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![
            Op::TrashTopDeck { player: me, n: 2 },
            Op::TrashTopDeck {
                player: 1 - me,
                n: 2,
            },
        ]))
    })
}

/// inherited `[When Attacking][OPT]`: by deleting 1 of your OTHER Digimon, gain ＜Security Attack +1＞.
const INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let own = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if own.is_empty() {
                return Vec::new();
            }
            own
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX3-057",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]2 if name contains [Guilmon].
        DigivolveReq {
            cost: 2,
            name: Some("ギルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By deleting 1 of your other Digimon, this Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【アタック時】［ターンに1回］他の自分のデジモン1体を消滅させることで、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）を得る。",
                "【攻擊時】［每回合1次］消滅我方1隻其他的數碼寶貝，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認的張數+1）。",
                "【攻击时】[每回合1次]可消灭我方的另1只数码宝贝，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 3000 DP or less. If no Digimon is deleted by this effect, trash the top 2 cards of both players' decks.",
                "【進化時】DP3000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、お互いのデッキを上から2枚破棄する。",
                "【進化時】消滅對方1隻DP值3000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，從雙方卡組最上面廢除2張卡片。",
                "【进化时】消灭对方1只DP不高于3000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，丢弃双方卡组最上方的2张卡牌。",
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Red-only Lv.3 [Guilmon] → matches ONLY the special "name contains [Guilmon]" line (cost 2),
    // not the Purple Lv.3 line — so the digivolve cost is forced (no line-choice prompt).
    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 delete target
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Special line: digivolve Growlmon onto a [Guilmon] (Lv.3) for cost 2 → [When Digivolving] deletes
    // 1 opponent ≤3000 DP.
    #[test]
    fn special_line_digivolve_then_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GUIL"])); // a [Guilmon] source (name contains Guilmon)
        g.players[0].hand = vec!["EX3-057".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-WEAK"])); // ≤3000 target
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ≤3000 Digimon deleted"
        );
        // The special line cost 2 (a Lv.3-source Purple line would be cost 3) — proves the Guilmon line.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 2,
            "paid the special [Guilmon] line cost 2"
        );
    }

    // [When Digivolving] with no ≤3000 opponent → trash top 2 of both decks.
    #[test]
    fn no_target_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &GUILMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].hand = vec!["EX3-057".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 5];
        g.players[1].deck = vec!["T-GUIL".into(); 5];
        // no opponent Digimon at all → "no Digimon is deleted"
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // §8-1-3 draw pulled 1 from p0's deck (5→4), then the mill trashed 2 more (4→2).
        assert_eq!(c.players[0].deck.len(), 2, "own deck: draw 1 + mill 2");
        assert_eq!(c.players[1].deck.len(), 3, "opponent deck milled by 2");
    }

    // (Q1814's family): the only ≤3000 DP target can't be deleted by effects — the pick
    // is still mandatory, the deletion is prevented, and "no Digimon is deleted by this effect"
    // is read from the applied report ⇒ both decks are milled anyway.
    #[test]
    fn immune_target_still_mills_both_decks() {
        static IMMUNE_WEAK: CardDef = CardDef {
            number: "T-IMMW",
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
        let reg = Registry::new(vec![&CARD, &GUILMON, &IMMUNE_WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].hand = vec!["EX3-057".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 5];
        g.players[1].deck = vec!["T-GUIL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-IMMW"])); // ≤3000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target must still be chosen");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        // §8-1-3 draw pulled 1 from p0's deck (5→4), then the mill trashed 2 more (4→2).
        assert_eq!(c.players[0].deck.len(), 2, "own deck: draw 1 + mill 2");
        assert_eq!(
            c.players[1].deck.len(),
            3,
            "nothing was deleted ⇒ the opponent's deck is milled too"
        );
    }

    // §15-7-2: the sacrificed OTHER Digimon has ＜Evade＞ and evades — the cost was not
    // paid, so ＜Security Attack +1＞ is never granted (only 1 security card is checked).
    #[test]
    fn evaded_cost_grants_no_security_attack() {
        static EVADER: CardDef = CardDef {
            number: "T-EVAD",
            name: "Evadermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            properties: &[Property::Evade],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ALLY, &LOW, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-057", "T-ALLY"]));
        g.players[0].battle.push(inst(2, &["T-EVAD"])); // the OTHER Digimon (the cost) — it evades
        g.players[1].security = vec!["T-LOW".into(), "T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the gate, then ＜Evade＞
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let sac = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the ＜Evade＞ Digimon stayed");
        assert!(
            sac.suspended,
            "＜Evade＞ suspended it instead of deleting it"
        );
        assert!(
            !has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the unpaid cost grants no ＜Security Attack +1＞"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "only 1 security card was checked"
        );
    }

    // Inherited [When Attacking][OPT]: delete 1 of your OTHER Digimon → the attacker gains
    // ＜Security Attack +1＞ for the turn.
    #[test]
    fn inherited_delete_other_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &ALLY, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Growlmon buried under a top so its inherited box is live; the attacker is iid 1.
        g.players[0].battle.push(inst(1, &["EX3-057", "T-ALLY"]));
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // the OTHER Digimon (cost)
        g.players[1].security = vec!["T-LOW".into(), "T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the OTHER Digimon was deleted (the cost)"
        );
        assert!(
            has_keyword(c, &reg, 1, Property::SecurityAttack(1))
                || !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker gained ＜Security Attack +1＞ (or has already left after checking 2 security)"
        );
    }
}
