use std::cell::RefCell;
use std::rc::{Rc, Weak};


#[derive(Debug)]
struct Nodo{
    valor:i32,
    padre:RefCell<Weak<Nodo>>,
    hijos:RefCell<Vec<Rc<Nodo>>>,
}


fn main() {
   let hoja = Rc::new(Nodo{
    valor:3,
    padre:RefCell::new(Weak::new()),
    hijos:RefCell::new(vec![]),
   });
   print!("hoja padre: {:?}", hoja.padre.borrow().upgrade() );

   let rama = Rc::new(Nodo{
    valor:5,
    padre:RefCell::new(Weak::new()),
    hijos:RefCell::new(vec![Rc::clone(&hoja)]),
   });
   *hoja.padre.borrow_mut() = Rc::downgrade(&rama);
    print!("hoja padre: {:?}", hoja.padre.borrow().upgrade() );
}
