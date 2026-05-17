public class NoSuchItemException extends Exception{
   
   public NoSuchItemException(){
      super("The item you are trying to order is not in inventory. Please select another item.");
   }
}
