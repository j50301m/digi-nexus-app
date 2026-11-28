//! BT4-034 Regalecusmon（レガレクスモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Sea Animal], Virus,
//! rarity C.
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//!         When you do, trigger ＜Draw 1＞ (Draw 1 card from your deck) and gain 1 memory.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_034::TRASH_PICK;

/// Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn opp_with_digivolution(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect()
}

fn when_attacking_trash_bottom(ctx: &Ctx) -> RunResult {
    let cands = opp_with_digivolution(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // Q1201: no trash ⇒ no draw / no memory
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid,
            count: Declared::Fixed(1),
        }],
        |ctx, applied| {
            Ok(if applied.count(0) > 0 {
                Outcome::Sequence(vec![
                    Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    },
                    Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-034",
    name: "レガレクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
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
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon. When you do, trigger ＜Draw 1＞ (Draw 1 card from your deck) and gain 1 memory.",
            "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。そうしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）して、メモリーを+1する。",
            "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。同時，《1抽》（從我方的卡組中抽取1張卡片），記憶體+1。",
            "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。那样做时，《抽1张卡》（从我方的卡组上方抽取1张卡牌），内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_trash_bottom(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trash_bottom_then_draw_and_gain() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-034"]));
        // Opponent Digimon with 2 under-cards (bottom = T-UNDER, then T-FILL, then top T-OPP).
        g.players[1]
            .battle
            .push(stack_of(10, &["T-UNDER", "T-FILL", "T-OPP"]));
        g.players[1].security = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        // The BOTTOM digivolution card (T-UNDER) was trashed; T-FILL stays under T-OPP.
        assert_eq!(opp.stack(), vec!["T-FILL".to_string(), "T-OPP".to_string()]);
        assert!(c.players[1].trash.iter().any(|x| x == "T-UNDER"));
        assert_eq!(c.players[0].hand.len(), 1, "drew 1");
        assert_eq!(crate::memory_from(c, 0) - mem_before, 1, "gained 1 memory");
    }

    #[test]
    fn no_trash_no_draw_no_memory() {
        // Q1201: the opponent's only Digimon has no digivolution cards ⇒ nothing happens.
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-034"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // no digivolution card
        g.players[1].security = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "a bare Digimon is still offered (Q2007)");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0, "no draw");
        assert_eq!(crate::memory_from(c, 0) - mem_before, 0, "no memory gain");
    }
    #[test]
    fn blocked_trash_gives_no_draw_or_memory() {
        static SHIELD: CardDef = CardDef {
            number: "T-SHIELD",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DigivolutionTrashByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHIELD, &UNDER, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-034"]));
        g.players[1]
            .battle
            .push(stack_of(10, &["T-UNDER", "T-SHIELD"]));
        g.players[1].security = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle[0].stack(),
            &["T-UNDER".to_string(), "T-SHIELD".to_string()]
        );
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(e.committed().players[0].deck.len(), 1);
        assert_eq!(e.committed().memory, 0);
    }

    /// The Japanese face prints 「水棲型」; the English face mistranslates it as [Sea Animal], so a
    /// requirement line written from the English face missed this card.
    #[test]
    fn a_line_requiring_the_printed_type_accepts_this_card() {
        let line = DigivolveReq {
            traits: &["水棲型"],
            ..DigivolveReq::EMPTY
        };
        assert!(
            line.traits
                .iter()
                .all(|t| crate::TraitRef::test_exact(t).matches(&crate::LiveCard::loose(&CARD)))
        );
        assert!(!crate::TraitRef::test_exact("Sea Animal").matches(&crate::LiveCard::loose(&CARD)));
    }
}
