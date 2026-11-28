//! EX7-017 SnowAgumon（ユキアグモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine, [Dinosaur].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   ＜Iceclad＞ (Other than against Security Digimon, compare the number of digivolution cards
//!     instead of DP in this Digimon's battles.)
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's
//!     Digimon.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_017::TRASH_TOP_PICK;

/// Inherited `[When Attacking][OPT]`: trash the top digivolution card of 1 opponent Digimon
/// (mandatory when a target exists). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn inherited_trash_top(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_TOP_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid: target,
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-017",
    name: "ユキアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    rule_traits: &["氷雪型"],
    properties: &[Property::Iceclad],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's Digimon.",
            "【アタック時】[ターンに1回]相手のデジモン1体の進化元を上から1枚破棄する。",
            "【攻擊時】［每回合1次］從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【攻击时】[每回合1次]丢弃对方1只数码宝贝最上方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_trash_top(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 carrier so SnowAgumon's inherited [When Attacking] is live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FTOP",
        name: "FoeTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_UNDER: CardDef = CardDef {
        number: "T-FUND",
        name: "FoeUnder",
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

    // Inherited [When Attacking][OPT]: buried SnowAgumon's carrier attacks → trash 1 opponent's
    // top digivolution card (form kept, the peeled card trashed).
    #[test]
    fn inherited_trashes_opp_top_digivolution_on_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE_TOP, &FOE_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-017", "T-TOP"])); // SnowAgumon buried
        g.players[1].battle.push(inst(10, &["T-FUND", "T-FTOP"])); // top DVC = T-FUND
        g.players[1].security = vec![SecCard::down("T-FUND".into())]; // weak security → attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-FTOP".to_string()],
            "top digivolution card trashed, form kept"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FUND".to_string()),
            "the peeled under-card is in trash"
        );
    }

    // REVERT-PROOF: an opponent Digimon with NO digivolution card is not a legal trash target.
    #[test]
    fn a_bare_opponent_digimon_is_still_offered() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE_TOP]);
        let no: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-017", "T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-FTOP"])); // bare Digimon
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-017".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &no,
            0,
        );
        assert!(
            inherited_trash_top(&ctx).is_err(),
            "the bare Digimon is offered as the target (Q2007); the pick pauses"
        );
    }
}
