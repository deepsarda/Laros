//! Names. Those that Laros can't find, or finds twice.

messages! {
    F005 {
        holes: [name, first],
        text: "`«name»` is already declared: it's «first»",
        help: ["Give this one another name."],
    }
    F006 {
        holes: [name, line],
        text: "`«name»` isn't declared yet: it's declared below, at «line»",
        help: ["Move its declaration above this line."],
    }
    F007 {
        Near {
            holes: [name, near],
            text: "`«name»` isn't declared",
            help: ["Check the spelling, or declare or import it. Did you mean `«near»`?"],
        }
        Unknown {
            holes: [name],
            text: "`«name»` isn't declared",
            help: ["Check the spelling, or declare or import it."],
        }
        // Other files of the project share it: `NoteId::Lines`, with a line for each import.
        InOtherFiles {
            holes: [name, imports],
            text: "`«name»` isn't declared",
            help: ["«imports»"],
        }
    }
    F034 {
        Near {
            holes: [name, near],
            text: "no type named «name» is declared or imported",
            help: ["Check the spelling, or import it: import { «name» } from \"…\". Did you mean «near»?"],
        }
        Unknown {
            holes: [name],
            text: "no type named «name» is declared or imported",
            help: ["Check the spelling, or import it: import { «name» } from \"…\"."],
        }
        InOtherFiles {
            holes: [name, imports],
            text: "no type named «name» is declared or imported",
            help: ["«imports»"],
        }
        InLaros {
            holes: [name, fix],
            text: "no type named «name» is declared or imported",
            help: ["«fix»"],
        }
    }
    F036 {
        Near {
            holes: [name, near],
            text: "no module named «name» is imported",
            help: ["Check the spelling, or import it: import * as «name» from \"…\". Did you mean «near»?"],
        }
        Unknown {
            holes: [name],
            text: "no module named «name» is imported",
            help: ["Check the spelling, or import it: import * as «name» from \"…\"."],
        }
    }
    F038 {
        Near {
            holes: [name, near],
            text: "`«name»` isn't a type parameter of this function",
            help: ["Write one of the function's own type parameters before `is`. Did you mean «near»?"],
        }
        Unknown {
            holes: [name],
            text: "`«name»` isn't a type parameter of this function",
            help: ["Write one of the function's own type parameters before `is`."],
        }
    }
    F049 {
        holes: [name, fix],
        text: "«name» is a type of your own, which is written without a dot",
        help: ["«fix»."],
    }
}
