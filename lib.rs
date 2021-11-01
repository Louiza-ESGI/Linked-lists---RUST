use std::iter::FromIterator;

pub struct List <T> { //DONE
    element : T,
    next : Option <Box<List<T>>>,
}

pub struct SimpleLinkedList<T> {   
    head: Option <Box<List<T>>>,
}

 //On crée une liste vide
impl<T> SimpleLinkedList<T> { //DONE
    pub fn new() -> Self {
        SimpleLinkedList {head : None}
    }

/*---------------------------------------------------------------*/

/* 
    Descritpion : is_empty() teste si la liste est vide
    Commentaires : 
        J'ai choisi d'utiliser la fonction len qui calcule la longueur de la liste, 
            Si la longueur == 0 : On retourne true
            Sinon, on retourne false    
*/
    pub fn is_empty(&self) -> bool { 
	    if self.len() == 0 { 
            return true;
        }
        return false;
    }


/*---------------------------------------------------------------*/

/* 
    Descritpion : len() retourne la longueur de la liste
    Commentaires : 
        1. On se positionne sur la tête de la liste
        2. Dans une boucle while, 
            2.a. On parcourt la liste et on incrémente la variable len qui calcule la langueur à chaque fois qu'on accède à un nouvel élément
            2.b. On se positionne ensuite sur l'élement suivant, et ainsi de suite
        3. La boucle while s'arrêtera quand il n'y aura plus d'élément sur lequel se positionner
*/
    pub fn len(&self) -> usize {
        let mut len = 0;   
        let mut pos = &self.head; 
        while let Some(c) = pos {
            pos = &c.next; 
            len += 1;
        }
        len
    }

/*---------------------------------------------------------------*/

/* 
    Descritpion : push() ajoute un élément au début de la liste
    Commentaires : 
        1. Cette fonction modifie la liste, il est donc nécessaire de prendre un self mutable
        2. On aura également besoin de la valeur à ajouter (_element) 
        3.On crée ensuite une nouvelle liste où stocker nos éléments
        4. Evidemment, le (element) de la new_list est le (_element)
        5. Et le head de l'ancienne devient le next de la nouvelle, tandis que l'élément ajouté devient le head :)
*/
    pub fn push(&mut self, _element: T) { //DONE
        let new_list = Box::new(List {
            element : _element,
            next : self.head.take(), //ou self.head.as_ref()
        });
        self.head = Some(new_list);
    }

/*---------------------------------------------------------------*/


/* 
    Descritpion : pop() supprime le premier élément de la liste
    Commentaires : 
        1. Cette fonction modifie la liste, il est donc nécessaire de prendre un self mutable
        2. Puisqu'il s'agit d'une suppresion, faudra tester si la liste est vide ou pas, si elle est vide on affiche un message d'erreur sinon on continue
        3. Dans le else :
            3.a. On supprime la tête de la liste en indiquant que la tête est le next
            4.b. Et on retourne ce qu'il y'a après la tête supprimée
*/
    pub fn pop(&mut self) -> Option<T> {
        if self.len() == 0  {
            return None;
        }
        else {
            let mut n = self.head.take().unwrap();
            self.head = n.next.take();
            Some(n.element) 
        }
    }

/*---------------------------------------------------------------*/
/* 
    Descritpion : peek() renvoie la référence du premier élément de la liste mais ne le supprime pas
    Commentaires : 
        1. On commence par faire un match pour vérifier la tête de la liste. 
        2. Si c'est vide :    
            2.a :  On ne retoure rien, logique.
        3. Sinon : 
            3.a : On l'affiche.
*/
    pub fn peek(&self) -> Option<&T> { 
        match self.head {
            None => None , 
            _ => Some(&self.head.as_ref().unwrap().element),
        }
    }

/*---------------------------------------------------------------*/
/* 
    Descritpion : rev() renverse la liste et la retourne
        1. On crée d'abord une nouvelle linked list pour y insérer les élemens du dernier au premier
        2. On fait ensuite une boucle while qui nous permettra de :
            2.a :  Supprimer en premier lieu le premier élément de la liste d'origine (self) à l'aide de la fonction pop() codée plus haud
            2.b :  Le remettre dans la nouvelle liste qu'on a nommée 'reversed' à l'aide de la fonction push()
            La boucle s'arrêtera quand il n'y a plus d'élément
        3. Et au final, on retourne la liste reversed.
*/

    pub fn rev(mut self) -> SimpleLinkedList<T> {
        let mut reversed = SimpleLinkedList::<T>::new();
        while let Some(element) = self.pop() {
            reversed.push(element);
        }
        reversed
    }
}

/*---------------------------------------------------------------*/
/*---------------------------------------------------------------*/


impl<T> FromIterator<T> for SimpleLinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(_iter: I) -> Self {
        let mut list = SimpleLinkedList::<T>::new();
        for i in _iter {
            list.push(i)
        }
        list
    }
} 

impl<T : Copy> Into<Vec<T>> for SimpleLinkedList<T>  {
    fn into(self) -> Vec<T> {
        let mut vec = Vec::<T>::new();
        let rev = self.rev();
        let mut pos = &rev.head;

        while let Some(c) = pos {
            pos = &c.next;
            vec.push(c.element);
        }
        vec
    }
}
